use crate::audio::{AudioOutput, MixerEvent};
use crate::engine::{render_melody, render_pad};
use crate::model::{MelodyBody, Pad};
use crate::queue::SharedBuffer;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PAD_PREVIEW_SEC: f32 = 1.2;
const PAD_RELEASE_FADE_MS: u32 = 25;
/// Re-trigger margin after a gated audition buffer ends.
const TAP_FREE_MS: u64 = 50;

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
struct PadKey {
    instrument: u8,
    note: u8,
    level: u8,
    brightness: u8,
    decay: u8,
    detune: u8,
    grit: u8,
    pan: u8,
    reso: u8,
    gate_ms: u32,
}

impl PadKey {
    fn of(pad: &Pad, gate_ms: u32) -> Self {
        Self { instrument: pad.instrument as u8, note: pad.note, level: pad.tweaks.level, brightness: pad.tweaks.brightness, decay: pad.tweaks.decay, detune: pad.tweaks.detune, grit: pad.tweaks.grit, pan: pad.tweaks.pan, reso: pad.tweaks.reso, gate_ms }
    }
}

struct Preview {
    id: u64,
    started: Instant,
    duration: Duration,
}

pub struct TuiAudio {
    output: AudioOutput,
    pad_cache: Arc<Mutex<HashMap<PadKey, SharedBuffer>>>,
    generation: u64,
    preview: Option<Preview>,
    next_id: u64,
    held: HashMap<usize, (u64, Option<Instant>)>,
}

impl TuiAudio {
    pub fn new(master: f32) -> Result<Self, crate::audio::AudioError> {
        let output = AudioOutput::start(master)?;
        Ok(Self { output, pad_cache: Arc::new(Mutex::new(HashMap::new())), generation: 0, preview: None, next_id: 1, held: HashMap::new() })
    }

    pub fn sample_rate(&self) -> u32 {
        self.output.sample_rate()
    }

    pub fn set_master(&self, volume: f32) {
        self.output.set_master(volume);
    }

    fn buffer_for(&mut self, pad: &Pad, gate_ms: u32) -> SharedBuffer {
        let key = PadKey::of(pad, gate_ms);
        if let Some(hit) = self.pad_cache.lock().ok().and_then(|cache| cache.get(&key).cloned()) {
            return hit;
        }
        let seconds = if gate_ms == u32::MAX { PAD_PREVIEW_SEC } else { gate_ms.max(1) as f32 / 1000.0 };
        let buffer: SharedBuffer = Arc::new(render_pad(pad, seconds, self.output.sample_rate()));
        if let Ok(mut cache) = self.pad_cache.lock() {
            cache.insert(key, buffer.clone());
        }
        buffer
    }

    pub fn play_pad(&mut self, pad: &Pad) {
        let buffer = self.buffer_for(pad, u32::MAX);
        let id = self.alloc_id();
        let _ = self.output.play(id, buffer, 1.0);
    }

    /// Start a gated pad voice. Re-presses while held (terminal key repeat)
    /// are ignored so a held key sounds once until [`Self::release_pad`].
    pub fn press_pad(&mut self, index: usize, pad: &Pad) {
        if self.held.contains_key(&index) {
            return;
        }
        let buffer = self.buffer_for(pad, u32::MAX);
        let id = self.alloc_id();
        if self.output.play(id, buffer, 1.0).is_ok() {
            self.held.insert(index, (id, None));
        }
    }

    /// One-shot audition gated to `gate_ms` (a step in the sequencer), so
    /// the piano preview sounds exactly like the placed note. Re-presses are
    /// swallowed until the buffer ends; [`Self::poll`] frees the slot.
    pub fn tap_pad(&mut self, index: usize, pad: &Pad, gate_ms: u32) {
        if self.held.contains_key(&index) {
            return;
        }
        let buffer = self.buffer_for(pad, gate_ms);
        let id = self.alloc_id();
        if self.output.play(id, buffer.clone(), 1.0).is_ok() {
            let play_ms = buffer.len() as u64 * 1000 / self.output.sample_rate() as u64;
            let free_at = Instant::now() + Duration::from_millis(play_ms + TAP_FREE_MS);
            self.held.insert(index, (id, Some(free_at)));
        }
    }

    pub fn release_pad(&mut self, index: usize) {
        if let Some((id, _)) = self.held.remove(&index) {
            self.output.stop(id, PAD_RELEASE_FADE_MS);
        }
    }

    pub fn stop_pads(&mut self) {
        for (_, (id, _)) in std::mem::take(&mut self.held) {
            self.output.stop(id, PAD_RELEASE_FADE_MS);
        }
    }

    pub fn pad_held(&self, index: usize) -> bool {
        self.held.contains_key(&index)
    }

    pub fn prerender(&mut self, pads: &[Pad]) {
        self.generation += 1;
        let generation = self.generation;
        let cache = self.pad_cache.clone();
        let rate = self.output.sample_rate();
        let pads = pads.to_vec();
        std::thread::spawn(move || {
            for pad in pads {
                let key = PadKey::of(&pad, u32::MAX);
                let already = cache.lock().map(|c| c.contains_key(&key)).unwrap_or(true);
                if already {
                    continue;
                }
                let buffer: SharedBuffer = Arc::new(render_pad(&pad, PAD_PREVIEW_SEC, rate));
                if let Ok(mut locked) = cache.lock() {
                    locked.insert(key, buffer);
                }
            }
            let _ = generation;
        });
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
            self.held.retain(|_, (held_id, _)| *held_id != id);
        }
        let now = Instant::now();
        self.held.retain(|_, (_, free_at)| free_at.is_none_or(|at| at > now));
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
        self.generation += 1;
        if let Ok(mut cache) = self.pad_cache.lock() {
            cache.clear();
        }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{InstrumentId, Tweaks};

    fn audio() -> TuiAudio {
        unsafe { std::env::set_var("NOT_TEST_NULL_AUDIO", "1") };
        TuiAudio::new(1.0).unwrap()
    }

    fn pad() -> Pad {
        Pad { instrument: InstrumentId::Blip, note: 80, tweaks: Tweaks::default(), voice: None, sound: None }
    }

    #[test]
    fn press_holds_and_release_frees() {
        let mut audio = audio();
        audio.press_pad(0, &pad());
        assert!(audio.pad_held(0));
        audio.press_pad(0, &pad());
        assert!(audio.pad_held(0));
        assert_eq!(audio.held.len(), 1);
        audio.release_pad(0);
        assert!(!audio.pad_held(0));
        audio.release_pad(0);
    }

    #[test]
    fn stop_pads_releases_everything() {
        let mut audio = audio();
        audio.press_pad(0, &pad());
        audio.press_pad(3, &pad());
        audio.stop_pads();
        assert!(!audio.pad_held(0));
        assert!(!audio.pad_held(3));
    }

    #[test]
    fn tap_holds_until_released() {
        let mut audio = audio();
        audio.tap_pad(0, &pad(), 50);
        assert!(audio.pad_held(0));
        audio.tap_pad(0, &pad(), 50);
        assert_eq!(audio.held.len(), 1);
        audio.release_pad(0);
        assert!(!audio.pad_held(0));
    }

    #[test]
    fn gated_buffer_is_shorter_than_preview() {
        let full = render_pad(&pad(), 1.2, 44100);
        let gated = render_pad(&pad(), 0.05, 44100);
        assert!(gated.len() < full.len());
        assert!(gated.len() > 44100 * 5 / 100);
    }
}
