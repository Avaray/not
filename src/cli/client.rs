use crate::daemon::{FinishedEvent, PROTO_VERSION, Request, RequestBody, Response, connect_stream};
use crate::model::*;
use interprocess::TryClone;
use interprocess::local_socket::Stream;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

pub struct DaemonClient {
    reader: BufReader<Stream>,
    writer: io::BufWriter<Stream>,
}

impl DaemonClient {
    pub fn connect(data_dir: &Path) -> io::Result<Self> {
        let stream = connect_stream(data_dir)?;
        let reader = BufReader::new(stream.try_clone()?);
        Ok(Self { reader, writer: io::BufWriter::new(stream) })
    }

    pub fn request(&mut self, body: RequestBody) -> io::Result<Response> {
        let request = Request { proto: PROTO_VERSION, body };
        let line = serde_json::to_string(&request).unwrap_or_default();
        self.writer.write_all(line.as_bytes())?;
        self.writer.write_all(b"\n")?;
        self.writer.flush()?;
        let mut response_line = String::new();
        if self.reader.read_line(&mut response_line)? == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "daemon disconnected"));
        }
        serde_json::from_str(&response_line).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
    }

    pub fn read_finished(&mut self) -> io::Result<FinishedEvent> {
        let mut line = String::new();
        if self.reader.read_line(&mut line)? == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "daemon disconnected"));
        }
        serde_json::from_str(&line).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
    }
}

pub enum ClientError {
    Unavailable,
}

pub fn ensure_daemon(data_dir: &Path) -> Result<DaemonClient, ClientError> {
    match DaemonClient::connect(data_dir) {
        Ok(mut client) => match client.request(RequestBody::Ping) {
            Ok(response) if response.version.as_deref() == Some(env!("CARGO_PKG_VERSION")) => return Ok(client),
            Ok(_) => {
                let _ = client.request(RequestBody::Shutdown);
            }
            Err(_) => {}
        },
        Err(_) => {}
    }
    if spawn_daemon(data_dir).is_err() {
        return Err(ClientError::Unavailable);
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if let Ok(mut client) = DaemonClient::connect(data_dir)
            && let Ok(response) = client.request(RequestBody::Ping)
            && response.version.as_deref() == Some(env!("CARGO_PKG_VERSION"))
        {
            return Ok(client);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    Err(ClientError::Unavailable)
}

#[cfg(unix)]
fn spawn_daemon(data_dir: &Path) -> io::Result<()> {
    use std::os::unix::process::CommandExt;
    let exe = std::env::current_exe()?;
    std::process::Command::new(exe).arg("--daemon").arg("--data-dir").arg(data_dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn()?;
    Ok(())
}

#[cfg(windows)]
fn spawn_daemon(data_dir: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = std::env::current_exe()?;
    std::process::Command::new(exe).arg("--daemon").arg("--data-dir").arg(data_dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW).spawn()?;
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn spawn_daemon(data_dir: &Path) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    std::process::Command::new(exe).arg("--daemon").arg("--data-dir").arg(data_dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    Ok(())
}

pub struct CommandInfo {
    pub name: String,
    pub melody: String,
    pub description: String,
    pub broken: Option<String>,
}

pub fn list_commands(data_dir: &Path) -> Result<(Vec<CommandInfo>, Vec<String>), DataError> {
    let factory = Factory::embedded();
    let (config, warnings) = load_config(data_dir)?;
    let mut infos = Vec::new();
    for (name, command) in &config.commands {
        match load_user_or_factory(data_dir, &factory, &command.melody) {
            Ok(body) => infos.push(CommandInfo { name: name.clone(), melody: command.melody.clone(), description: body.description.clone(), broken: None }),
            Err(_) => infos.push(CommandInfo { name: name.clone(), melody: command.melody.clone(), description: String::new(), broken: Some(command.melody.clone()) }),
        }
    }
    Ok((infos, warnings))
}
