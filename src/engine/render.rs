use crate::engine::limiter;
use crate::engine::osc::{fnv_seed, midi_to_freq};
use crate::engine::params::{LayeredVoice, NoiseKind, OscKind, VoiceParams, apply_tweaks_layered, instrument_params};
use crate::engine::voice::render_layered;
use crate::model::{MelodyBody, Pad, TICKS_PER_QUARTER};

pub const NOTE_MAX_SEC: f32 = 15.0;
pub const MELODY_MAX_SEC: f32 = 90.0;
pub const RENDER_RATE: u32 = 44_100;

pub fn tick_to_sec(ticks: u32, tempo: u32) -> f32 {
    ticks as f32 * 60.0 / tempo.max(1) as f32 / TICKS_PER_QUARTER as f32
}

pub fn melody_end_sec(body: &MelodyBody) -> f32 {
    body.events.iter().map(|e| tick_to_sec(e.start + e.len, body.tempo)).fold(0.0, f32::max)
}

/// Resolve a pad to render params: the embedded custom voice when present
/// (format v2), otherwise the baked-in instrument. Tweaks apply on top either way.
pub fn pad_voice(pad: &Pad) -> LayeredVoice {
    match &pad.voice {
        Some(custom) => apply_tweaks_layered(custom, &pad.tweaks),
        None => apply_tweaks_layered(&instrument_params(pad.instrument), &pad.tweaks),
    }
}

/// Deterministic seed words for a custom voice, so two customs on the same
/// instrument + note still randomize (LFSR, noise) independently.
fn voice_seed_parts(voice: &LayeredVoice, out: &mut Vec<u64>) {
    fn push_params(p: &VoiceParams, out: &mut Vec<u64>) {
        let osc = |k: OscKind| match k {
            OscKind::Sine => 0,
            OscKind::Tri => 1,
            OscKind::Saw => 2,
            OscKind::Square => 3,
        };
        out.push(osc(p.osc_a) | (p.osc_b.map(osc).unwrap_or(9) << 4));
        out.push(
            match p.noise_kind {
                NoiseKind::White => 0,
                NoiseKind::LfsrLong => 1,
                NoiseKind::LfsrShort => 2,
            } | ((p.mono as u64) << 4)
                | ((p.karplus as u64) << 5),
        );
        for v in [
            p.osc_mix,
            p.osc_b_shift_st,
            p.tone_mix,
            p.pulse_width,
            p.pwm_rate_hz,
            p.pwm_depth,
            p.ring_mix,
            p.ring_hz,
            p.detune_cents,
            p.attack_ms,
            p.decay_ms,
            p.sustain_level,
            p.release_ms,
            p.cutoff_hz,
            p.resonance,
            p.cutoff_env_st,
            p.cutoff_env_ms,
            p.hp_cutoff_hz,
            p.keytrack,
            p.drive,
            p.crush_bits,
            p.crush_rate_hz,
            p.vibrato_rate_hz,
            p.vibrato_cents,
            p.vibrato_delay_ms,
            p.tremolo_rate_hz,
            p.tremolo_depth,
            p.glide_ms,
            p.glide_from_st,
            p.pitch_drop_st,
            p.pitch_drop_ms,
            p.fm_ratio,
            p.fm_index,
            p.fm_decay_ms,
            p.fm_sustain,
            p.noise_mix,
            p.noise_decay_ms,
            p.noise_sustain,
            p.noise_rate_hz,
            p.noise_lp_hz,
            p.noise_hp_hz,
            p.karplus_damping,
            p.sub_mix,
            p.delay_ms,
            p.delay_mix,
            p.delay_fb,
            p.verb_mix,
            p.chorus_mix,
            p.chorus_rate_hz,
            p.chorus_depth_ms,
            p.pan,
            p.gain,
        ] {
            out.push(v.to_bits() as u64);
        }
    }
    push_params(&voice.main, out);
    match &voice.sub {
        Some(sub) => {
            out.push(sub.offset_ms.to_bits() as u64);
            out.push(sub.level.to_bits() as u64);
            push_params(&sub.params, out);
        }
        None => out.push(u64::MAX),
    }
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
        let params = pad_voice(pad);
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
    let mut parts = vec![pad.instrument as u64, pad.note as u64];
    if let Some(custom) = &pad.voice {
        voice_seed_parts(custom, &mut parts);
    }
    let seed = fnv_seed(&parts);
    let params = pad_voice(pad);
    let mut out = render_layered(&params, freq, seconds.min(NOTE_MAX_SEC), sample_rate, seed);
    limiter::limit(&mut out, sample_rate);
    out
}
