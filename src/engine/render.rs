use crate::engine::limiter;
use crate::engine::osc::{fnv_seed, midi_to_freq};
use crate::engine::params::{apply_tweaks_layered, instrument_params};
use crate::engine::voice::render_layered;
use crate::model::{MelodyBody, Pad, TICKS_PER_QUARTER};

pub const NOTE_MAX_SEC: f32 = 3.0;
pub const MELODY_MAX_SEC: f32 = 10.0;
pub const RENDER_RATE: u32 = 44_100;

pub fn tick_to_sec(ticks: u32, tempo: u32) -> f32 {
    ticks as f32 * 60.0 / tempo.max(1) as f32 / TICKS_PER_QUARTER as f32
}

pub fn melody_end_sec(body: &MelodyBody) -> f32 {
    body.events.iter().map(|e| tick_to_sec(e.start + e.len, body.tempo)).fold(0.0, f32::max)
}

pub fn render_melody(body: &MelodyBody, sample_rate: u32) -> Vec<[f32; 2]> {
    let sr = sample_rate.max(8000) as f32;
    let end = (melody_end_sec(body) + 1.0).min(MELODY_MAX_SEC);
    let mut bus = vec![[0.0; 2]; ((end * sr) as usize).max(1)];
    for (index, event) in body.events.iter().enumerate() {
        let Some(pad) = body.kit.pads.get(event.pad) else { continue };
        let freq = midi_to_freq(pad.note);
        let note_sec = tick_to_sec(event.len, body.tempo).min(NOTE_MAX_SEC);
        let seed = fnv_seed(&[body.tempo as u64, index as u64, event.pad as u64, pad.instrument as u64, pad.note as u64, event.start as u64, event.len as u64]);
        let params = apply_tweaks_layered(&instrument_params(pad.instrument), &pad.tweaks);
        let voice = render_layered(&params, freq, note_sec, sample_rate, seed);
        let offset = (tick_to_sec(event.start, body.tempo) * sr) as usize;
        for (i, frame) in voice.iter().enumerate() {
            if let Some(slot) = bus.get_mut(offset + i) {
                slot[0] += frame[0];
                slot[1] += frame[1];
            }
        }
    }
    for frame in bus.iter_mut() {
        frame[0] *= body.volume;
        frame[1] *= body.volume;
    }
    let fade = ((0.002 * sr) as usize).max(1).min(bus.len());
    for (i, frame) in bus.iter_mut().enumerate().take(fade) {
        let k = i as f32 / fade as f32;
        frame[0] *= k;
        frame[1] *= k;
    }
    let fade_out = ((0.01 * sr) as usize).max(1).min(bus.len());
    for (i, frame) in bus.iter_mut().rev().enumerate().take(fade_out) {
        let k = i as f32 / fade_out as f32;
        frame[0] *= k;
        frame[1] *= k;
    }
    limiter::limit(&mut bus, sample_rate);
    bus
}

pub fn render_pad(pad: &Pad, seconds: f32, sample_rate: u32) -> Vec<[f32; 2]> {
    let freq = midi_to_freq(pad.note);
    let seed = fnv_seed(&[pad.instrument as u64, pad.note as u64]);
    let params = apply_tweaks_layered(&instrument_params(pad.instrument), &pad.tweaks);
    let mut out = render_layered(&params, freq, seconds.min(NOTE_MAX_SEC), sample_rate, seed);
    limiter::limit(&mut out, sample_rate);
    out
}
