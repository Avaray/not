use crate::audio::mixer::{CallbackState, MixerCommand, MixerEvent};
use crate::audio::spsc::{self, Receiver, Sender};
use crate::queue::SharedBuffer;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use thiserror::Error;

pub const NULL_AUDIO_ENV: &str = "NOT_TEST_NULL_AUDIO";
pub const NULL_SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("audio device unavailable")]
    NoDevice,
    #[error("audio stream failed: {0}")]
    Stream(String),
    #[error("unsupported channel count: {0}")]
    UnsupportedChannels(u16),
    #[error("audio command queue is full")]
    QueueFull,
}

pub struct AudioOutput {
    commands: Sender<MixerCommand>,
    events: Receiver<MixerEvent>,
    sample_rate: u32,
    _stream: Option<cpal::Stream>,
    _null: Option<NullSink>,
}

impl AudioOutput {
    pub fn start(master: f32) -> Result<Self, AudioError> {
        if std::env::var(NULL_AUDIO_ENV).as_deref() == Ok("1") {
            return Self::start_null();
        }
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or(AudioError::NoDevice)?;
        let supported = device.default_output_config().map_err(|e| AudioError::Stream(e.to_string()))?;
        if !matches!(supported.sample_format(), cpal::SampleFormat::F32) {
            return Err(AudioError::Stream(format!("unsupported sample format {:?}", supported.sample_format())));
        }
        let channels = supported.channels();
        if channels != 1 && channels != 2 {
            return Err(AudioError::UnsupportedChannels(channels));
        }
        let sample_rate = supported.sample_rate();
        let config: cpal::StreamConfig = supported.into();
        let (cmd_tx, cmd_rx) = spsc::channel();
        let (ev_tx, ev_rx) = spsc::channel();
        let mut state = CallbackState::new(cmd_rx, ev_tx, master);
        let stream = device.build_output_stream(config, move |data: &mut [f32], _| state.process(data, channels, sample_rate), |e| eprintln!("audio stream error: {e}"), None).map_err(|e| AudioError::Stream(e.to_string()))?;
        stream.play().map_err(|e| AudioError::Stream(e.to_string()))?;
        Ok(Self { commands: cmd_tx, events: ev_rx, sample_rate, _stream: Some(stream), _null: None })
    }

    fn start_null() -> Result<Self, AudioError> {
        let (cmd_tx, cmd_rx) = spsc::channel();
        let (ev_tx, ev_rx) = spsc::channel();
        let running = Arc::new(AtomicBool::new(true));
        let thread_running = running.clone();
        let handle = std::thread::spawn(move || null_loop(cmd_rx, ev_tx, thread_running));
        Ok(Self { commands: cmd_tx, events: ev_rx, sample_rate: NULL_SAMPLE_RATE, _stream: None, _null: Some(NullSink { running, handle: Some(handle) }) })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn play(&self, id: u64, buffer: SharedBuffer, volume: f32) -> Result<(), AudioError> {
        let mut command = MixerCommand::Play { id, buffer, volume };
        for _ in 0..500 {
            match self.commands.push(command) {
                Ok(()) => return Ok(()),
                Err(returned) => {
                    command = returned;
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
        }
        Err(AudioError::QueueFull)
    }

    pub fn stop(&self, id: u64, fade_ms: u32) {
        let _ = self.commands.push(MixerCommand::Stop { id, fade_ms });
    }

    pub fn stop_all(&self, fade_ms: u32) {
        let _ = self.commands.push(MixerCommand::StopAll { fade_ms });
    }

    pub fn set_master(&self, volume: f32) {
        let _ = self.commands.push(MixerCommand::SetMasterVolume(volume));
    }

    pub fn drain_events(&self) -> Vec<MixerEvent> {
        self.events.drain()
    }
}

struct NullSink {
    running: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Drop for NullSink {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn null_loop(commands: Receiver<MixerCommand>, events: Sender<MixerEvent>, running: Arc<AtomicBool>) {
    let mut generation: u64 = 0;
    let mut current: Option<u64> = None;
    while running.load(Ordering::Acquire) {
        match commands.pop() {
            Some(MixerCommand::Play { id, buffer, .. }) => {
                current = Some(id);
                let my_generation = generation;
                let ms = (buffer.len() as u64 * 1000 / NULL_SAMPLE_RATE as u64).max(1);
                let slept = std::time::Instant::now();
                while slept.elapsed().as_millis() < ms as u128 {
                    if !running.load(Ordering::Acquire) || my_generation != generation {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                if my_generation == generation {
                    current = None;
                    let _ = events.push(MixerEvent::Finished { id });
                }
            }
            Some(MixerCommand::Stop { id, .. }) => {
                if current == Some(id) {
                    current = None;
                    generation += 1;
                }
            }
            Some(MixerCommand::StopAll { .. }) => {
                current = None;
                generation += 1;
            }
            Some(MixerCommand::SetMasterVolume(_)) => {}
            None => std::thread::sleep(std::time::Duration::from_millis(2)),
        }
    }
}
