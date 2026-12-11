use crate::audio::{AudioOutput, MixerEvent};
use crate::daemon::protocol::*;
use crate::engine::render_melody;
use crate::model::*;
use crate::queue::{PushOutcome, Scheduler, SharedBuffer, SystemClock};
use interprocess::TryClone;
use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{ConnectOptions, GenericFilePath, ListenerOptions, Stream, ToFsName};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

pub fn socket_name_string(data_dir: &Path) -> String {
    #[cfg(unix)]
    {
        socket_path(data_dir).to_string_lossy().into_owned()
    }
    #[cfg(windows)]
    {
        format!(r"\\.\pipe\not-{:016x}", fnv_str(&data_dir.to_string_lossy()))
    }
    #[cfg(not(any(unix, windows)))]
    {
        socket_path(data_dir).to_string_lossy().into_owned()
    }
}

#[cfg(windows)]
fn fnv_str(text: &str) -> u64 {
    let mut hash: u64 = 0xCBF29CE484222325;
    for byte in text.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001B3);
    }
    hash
}

pub fn connect_stream(data_dir: &Path) -> io::Result<Stream> {
    let name_string = socket_name_string(data_dir);
    let name = name_string.as_str().to_fs_name::<GenericFilePath>()?;
    ConnectOptions::new().name(name).connect_sync()
}

enum BindOutcome {
    Bound(interprocess::local_socket::Listener),
    AlreadyRunning,
    Failed(String),
}

fn bind_socket(data_dir: &Path) -> BindOutcome {
    let name_string = socket_name_string(data_dir);
    let name = match name_string.as_str().to_fs_name::<GenericFilePath>() {
        Ok(name) => name,
        Err(e) => return BindOutcome::Failed(format!("bad socket name: {e}")),
    };
    match ListenerOptions::new().name(name).create_sync() {
        Ok(listener) => BindOutcome::Bound(listener),
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => match connect_stream(data_dir) {
            Ok(_) => BindOutcome::AlreadyRunning,
            Err(_) => {
                #[cfg(unix)]
                let _ = fs::remove_file(socket_path(data_dir));
                let name_string = socket_name_string(data_dir);
                match name_string.as_str().to_fs_name::<GenericFilePath>() {
                    Ok(name) => match ListenerOptions::new().name(name).create_sync() {
                        Ok(listener) => BindOutcome::Bound(listener),
                        Err(e) => BindOutcome::Failed(format!("cannot bind socket: {e}")),
                    },
                    Err(e) => BindOutcome::Failed(format!("bad socket name: {e}")),
                }
            }
        },
        Err(e) => BindOutcome::Failed(format!("cannot bind socket: {e}")),
    }
}

enum Job {
    Connect,
    Disconnect,
    Request { body: RequestBody, reply: mpsc::Sender<String>, waiter: mpsc::Sender<String> },
}

enum PlayError {
    UnknownCommand { available: Vec<String> },
    MissingMelody { command: String, melody: String },
    UnreadableMelody { name: String, message: String },
    CorruptConfig { message: String },
}

struct PlayTarget {
    key: String,
    body: MelodyBody,
    repeats: u32,
    gap_ms: u64,
    volume: f32,
}

fn resolve_target(config: &ConfigFile, data_dir: &Path, factory: &Factory, name: &str, repeat: Option<u32>, gap_ms: Option<u32>, volume: Option<f32>) -> Result<PlayTarget, PlayError> {
    if let Some(command) = config.commands.get(name) {
        let body = match load_user_or_factory(data_dir, factory, &command.melody) {
            Ok(body) => body,
            Err(DataError::MelodyNotFound { .. }) => return Err(PlayError::MissingMelody { command: name.to_string(), melody: command.melody.clone() }),
            Err(e) => return Err(PlayError::UnreadableMelody { name: command.melody.clone(), message: e.to_string() }),
        };
        let repeats = repeat.or(command.repeat.as_ref().map(|r| r.count)).unwrap_or(body.repeat.count).clamp(1, 10);
        let gap = gap_ms.or(command.repeat.as_ref().map(|r| r.gap_ms)).unwrap_or(body.repeat.gap_ms).min(5000) as u64;
        let volume = volume.or(command.volume).unwrap_or(body.volume).clamp(0.0, 1.0);
        return Ok(PlayTarget { key: command.melody.clone(), body, repeats, gap_ms: gap, volume });
    }
    let body = match load_user_or_factory(data_dir, factory, name) {
        Ok(body) => body,
        Err(DataError::MelodyNotFound { .. }) => return Err(PlayError::UnknownCommand { available: config.commands.keys().cloned().collect() }),
        Err(e) => return Err(PlayError::UnreadableMelody { name: name.to_string(), message: e.to_string() }),
    };
    let repeats = repeat.unwrap_or(body.repeat.count).clamp(1, 10);
    let gap = gap_ms.unwrap_or(body.repeat.gap_ms).min(5000) as u64;
    let volume = volume.unwrap_or(body.volume).clamp(0.0, 1.0);
    Ok(PlayTarget { key: name.to_string(), body, repeats, gap_ms: gap, volume })
}

fn play_error_response(error: PlayError) -> Response {
    match error {
        PlayError::UnknownCommand { available } => Response::err("unknown_command", format!("unknown command or melody. available: {}", available.join(", ")), Some(available)),
        PlayError::MissingMelody { command, melody } => Response::err("missing_melody", format!("command '{command}' points to missing melody '{melody}'"), None),
        PlayError::UnreadableMelody { name, message } => Response::err("unreadable_melody", format!("melody '{name}' is unreadable: {message}"), None),
        PlayError::CorruptConfig { message } => Response::err("corrupt_config", message, None),
    }
}

struct Daemon {
    data_dir: PathBuf,
    factory: Factory,
    scheduler: Scheduler<SystemClock>,
    audio: AudioOutput,
    jobs: mpsc::Receiver<Job>,
    in_flight: Option<u64>,
    waiters: HashMap<u64, Vec<mpsc::Sender<String>>>,
    clients: usize,
    last_active: Instant,
    idle_timeout: Duration,
    shutdown: bool,
}

impl Daemon {
    fn touch(&mut self) {
        self.last_active = Instant::now();
    }

    fn notify(&mut self, id: u64) {
        if let Some(senders) = self.waiters.remove(&id) {
            let line = serde_json::to_string(&FinishedEvent::new(id)).unwrap_or_default();
            for sender in senders {
                let _ = sender.send(line.clone());
            }
        }
    }

    fn notify_all(&mut self) {
        let ids: Vec<u64> = self.waiters.keys().cloned().collect();
        for id in ids {
            self.notify(id);
        }
    }

    fn apply_config(&mut self, config: &ConfigFile) {
        self.scheduler.set_limits(config.settings.max_queue as usize, config.settings.max_queue_seconds as u64);
        self.audio.set_master(config.settings.master_volume);
        self.idle_timeout = Duration::from_secs(config.settings.idle_timeout_s.max(1));
    }

    fn handle_request(&mut self, body: RequestBody, reply: mpsc::Sender<String>, waiter: mpsc::Sender<String>) {
        self.touch();
        match body {
            RequestBody::Ping => {
                let _ = reply.send(serde_json::to_string(&Response::version()).unwrap_or_default());
            }
            RequestBody::Stop => {
                self.scheduler.clear();
                self.in_flight = None;
                self.audio.stop_all(20);
                self.notify_all();
                let _ = reply.send(serde_json::to_string(&Response::ok()).unwrap_or_default());
            }
            RequestBody::Shutdown => {
                let _ = reply.send(serde_json::to_string(&Response::ok()).unwrap_or_default());
                self.shutdown = true;
            }
            RequestBody::Play { name, repeat, gap_ms, volume, wait } => {
                let config = match load_config(&self.data_dir) {
                    Ok((config, warnings)) => {
                        for warning in warnings {
                            eprintln!("warning: {warning}");
                        }
                        config
                    }
                    Err(e) => {
                        let response = play_error_response(PlayError::CorruptConfig { message: e.to_string() });
                        let _ = reply.send(serde_json::to_string(&response).unwrap_or_default());
                        return;
                    }
                };
                self.apply_config(&config);
                let target = match resolve_target(&config, &self.data_dir, &self.factory, &name, repeat, gap_ms, volume) {
                    Ok(target) => target,
                    Err(e) => {
                        let response = play_error_response(e);
                        let _ = reply.send(serde_json::to_string(&response).unwrap_or_default());
                        return;
                    }
                };
                let buffer: SharedBuffer = std::sync::Arc::new(render_melody(&target.body, self.audio.sample_rate()));
                let duration_ms = (buffer.len() as u64 * 1000 / self.audio.sample_rate() as u64).max(1);
                match self.scheduler.push(target.key, buffer, duration_ms, target.repeats, target.gap_ms, target.volume) {
                    PushOutcome::Queued { id } | PushOutcome::Coalesced { id } => {
                        if wait {
                            self.waiters.entry(id).or_default().push(waiter);
                        }
                        let _ = reply.send(serde_json::to_string(&Response::ok()).unwrap_or_default());
                    }
                    PushOutcome::QueueFull => {
                        let response = Response::err("queue_full", "queue is full, sound skipped".to_string(), None);
                        let _ = reply.send(serde_json::to_string(&response).unwrap_or_default());
                    }
                }
            }
        }
    }

    fn pump_events(&mut self) {
        for event in self.audio.drain_events() {
            let MixerEvent::Finished { id } = event;
            let now = self.scheduler.now_ms();
            self.scheduler.finish(id, now);
            if self.in_flight == Some(id) {
                self.in_flight = None;
            }
            if self.scheduler.find(id).is_none() {
                self.notify(id);
            }
            self.touch();
        }
    }

    fn dispatch(&mut self) {
        if self.in_flight.is_some() {
            return;
        }
        let Some(index) = self.scheduler.next() else { return };
        let entry = &self.scheduler.entries()[index];
        let (id, buffer, volume) = (entry.id, entry.buffer.clone(), entry.volume);
        match self.audio.play(id, buffer, volume) {
            Ok(()) => {
                self.in_flight = Some(id);
                self.touch();
            }
            Err(e) => {
                eprintln!("audio play failed: {e}");
                self.scheduler.finish(id, self.scheduler.now_ms());
                if self.scheduler.find(id).is_none() {
                    self.notify(id);
                }
            }
        }
    }

    fn idle_expired(&self) -> bool {
        self.scheduler.is_empty() && self.in_flight.is_none() && self.clients == 0 && self.last_active.elapsed() > self.idle_timeout
    }
}

fn handle_connection(stream: Stream, jobs: mpsc::Sender<Job>) {
    let reader = match stream.try_clone() {
        Ok(clone) => BufReader::new(clone),
        Err(_) => return,
    };
    let mut writer = std::io::BufWriter::new(stream);
    if jobs.send(Job::Connect).is_err() {
        return;
    }
    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let request: Request = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(_) => {
                let response = Response::err("bad_request", "invalid JSON".to_string(), None);
                if write_line(&mut writer, &response).is_err() {
                    break;
                }
                continue;
            }
        };
        if request.proto != PROTO_VERSION {
            let response = Response::err("bad_protocol", format!("unsupported protocol {}", request.proto), None);
            if write_line(&mut writer, &response).is_err() {
                break;
            }
            continue;
        }
        let wants_wait = matches!(&request.body, RequestBody::Play { wait: true, .. });
        let (reply_tx, reply_rx) = mpsc::channel();
        let (wait_tx, wait_rx) = mpsc::channel();
        if jobs.send(Job::Request { body: request.body, reply: reply_tx, waiter: wait_tx }).is_err() {
            break;
        }
        let response_line = match reply_rx.recv() {
            Ok(line) => line,
            Err(_) => break,
        };
        if write_raw_line(&mut writer, &response_line).is_err() {
            break;
        }
        let ok = serde_json::from_str::<Response>(&response_line).map(|r| r.ok).unwrap_or(false);
        if wants_wait && ok {
            match wait_rx.recv() {
                Ok(finished) => {
                    if write_raw_line(&mut writer, &finished).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    }
    let _ = jobs.send(Job::Disconnect);
}

fn write_line(writer: &mut std::io::BufWriter<Stream>, response: &Response) -> io::Result<()> {
    let line = serde_json::to_string(response).unwrap_or_default();
    write_raw_line(writer, &line)
}

fn write_raw_line(writer: &mut std::io::BufWriter<Stream>, line: &str) -> io::Result<()> {
    writer.write_all(line.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()
}

pub fn run(data_dir: &Path) -> i32 {
    let listener = match bind_socket(data_dir) {
        BindOutcome::Bound(listener) => listener,
        BindOutcome::AlreadyRunning => return 0,
        BindOutcome::Failed(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let (startup_config, _) = load_config(data_dir).unwrap_or((seed_config(&Factory::embedded()), Vec::new()));
    let audio = match AudioOutput::start(startup_config.settings.master_volume) {
        Ok(audio) => audio,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let (job_tx, job_rx) = mpsc::channel();
    let mut daemon = Daemon {
        data_dir: data_dir.to_path_buf(),
        factory: Factory::embedded(),
        scheduler: Scheduler::new(SystemClock::new(), startup_config.settings.max_queue as usize, startup_config.settings.max_queue_seconds as u64),
        audio,
        jobs: job_rx,
        in_flight: None,
        waiters: HashMap::new(),
        clients: 0,
        last_active: Instant::now(),
        idle_timeout: Duration::from_secs(startup_config.settings.idle_timeout_s.max(1)),
        shutdown: false,
    };
    let stopping = Arc::new(AtomicBool::new(false));
    let accept_stopping = stopping.clone();
    let accept_jobs = job_tx.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if accept_stopping.load(Ordering::Acquire) {
                break;
            }
            match stream {
                Ok(stream) => {
                    let jobs = accept_jobs.clone();
                    std::thread::spawn(move || handle_connection(stream, jobs));
                }
                Err(_) => break,
            }
        }
    });

    loop {
        match daemon.jobs.recv_timeout(Duration::from_millis(20)) {
            Ok(Job::Connect) => {
                daemon.clients += 1;
                daemon.touch();
            }
            Ok(Job::Disconnect) => {
                daemon.clients = daemon.clients.saturating_sub(1);
                daemon.touch();
            }
            Ok(Job::Request { body, reply, waiter }) => daemon.handle_request(body, reply, waiter),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        daemon.pump_events();
        daemon.dispatch();
        if daemon.shutdown || daemon.idle_expired() {
            break;
        }
    }
    stopping.store(true, Ordering::Release);
    let _ = connect_stream(data_dir);
    #[cfg(unix)]
    let _ = fs::remove_file(socket_path(data_dir));
    0
}
