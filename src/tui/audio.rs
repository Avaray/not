use crate::audio::{AudioOutput, MixerEvent};
use crate::engine::{render_melody, render_pad};
use crate::model::{MelodyBody, Pad};
use crate::queue::SharedBuffer;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

const PAD_PREVIEW_SEC: f32 = 1.2;

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
struct PadKey {
    instrument: u8,
    note: u8,
    level: u8,
    brightness: u8,
    decay: u8,
    detune: u8,
    grit: u8,
}

impl PadKey {
    fn of(pad: &Pad) -> Self {
        Self { instrument: pad.instrument as u8, note: pad.note, level: pad.tweaks.level, brightness: pad.tweaks.brightness, decay: pad.tweaks.decay, detune: pad.tweaks.detune, grit: pad.tweaks.grit }
    }
}

struct Preview {
    id: u64,
    started: Instant,
    duration: Duration,
}

pub struct TuiAudio {
    output: AudioOutput,
    pad_cache: HashMap<PadKey, SharedBuffer>,
    preview: Option<Preview>,
    next_id: u64,
}

impl TuiAudio {
    pub fn new(master: f32) -> Result<Self, crate::audio::AudioError> {
        Ok(Self { output: AudioOutput::start(master)?, pad_cache: HashMap::new(), preview: None, next_id: 1 })
    }

    pub fn sample_rate(&self) -> u32 {
        self.output.sample_rate()
    }

    pub fn set_master(&self, volume: f32) {
        self.output.set_master(volume);
    }

    pub fn play_pad(&mut self, pad: &Pad) {
        let key = PadKey::of(pad);
        let buffer = self.pad_cache.entry(key).or_insert_with(|| Arc::new(render_pad(pad, PAD_PREVIEW_SEC, self.output.sample_rate()))).clone();
        let id = self.alloc_id();
        let _ = self.output.play(id, buffer, 1.0);
    }

    pub fn play_melody(&mut self, body: &MelodyBody) {
        self.stop_preview();
        let buffer: SharedBuffer = Arc::new(render_melody(body, self.output.sample_rate()));
        let duration = Duration::from_millis((buffer.len() as u64 * 1000 / self.output.sample_rate() as u64).max(1));
        let id = self.alloc_id();
        if self.output.play(id, buffer, 1.0).is_ok() {
            self.preview = Some(Preview { id, started: Instant::now(), duration });
        }
    }

    pub fn stop_preview(&mut self) {
        self.preview = None;
        self.output.stop_all(20);
    }

    pub fn poll(&mut self) {
        for event in self.output.drain_events() {
            let MixerEvent::Finished { id } = event;
            if self.preview.as_ref().is_some_and(|preview| preview.id == id) {
                self.preview = None;
            }
        }
    }

    pub fn position(&self) -> Option<Duration> {
        self.preview.as_ref().map(|preview| preview.started.elapsed().min(preview.duration))
    }

    pub fn preview_duration(&self) -> Option<Duration> {
        self.preview.as_ref().map(|preview| preview.duration)
    }

    pub fn is_playing(&self) -> bool {
        self.preview.is_some()
    }

    pub fn clear_cache(&mut self) {
        self.pad_cache.clear();
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}
