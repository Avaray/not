use crate::model::{InstrumentId, Tweaks};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OscKind {
    Sine,
    Tri,
    Saw,
    Square,
}

/// Noise generator flavor. LFSR modes emulate the NES noise channel
/// (short = metallic); White is plain white noise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoiseKind {
    #[default]
    White,
    LfsrLong,
    LfsrShort,
}

/// Full voice definition. Files may specify a sparse subset; anything missing
/// falls back to `Default`, so hand-written presets only carry what matters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceParams {
    pub osc_a: OscKind,
    pub osc_b: Option<OscKind>,
    pub osc_mix: f32,
    pub osc_b_shift_st: f32,
    /// Oscillator (tone) level; 0 mutes the tone for noise-only presets.
    pub tone_mix: f32,
    /// Collapse the voice to mono (right = left) after all processing.
    pub mono: bool,
    pub pulse_width: f32,
    pub pwm_rate_hz: f32,
    pub pwm_depth: f32,
    pub ring_mix: f32,
    pub ring_hz: f32,
    pub detune_cents: f32,
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sustain_level: f32,
    pub release_ms: f32,
    pub cutoff_hz: f32,
    pub resonance: f32,
    pub cutoff_env_st: f32,
    pub cutoff_env_ms: f32,
    pub hp_cutoff_hz: f32,
    pub keytrack: f32,
    pub drive: f32,
    pub crush_bits: f32,
    /// Sample-and-hold rate in Hz before level crushing; 0 = off.
    pub crush_rate_hz: f32,
    pub vibrato_rate_hz: f32,
    pub vibrato_cents: f32,
    pub vibrato_delay_ms: f32,
    pub tremolo_rate_hz: f32,
    pub tremolo_depth: f32,
    pub glide_ms: f32,
    pub glide_from_st: f32,
    pub pitch_drop_st: f32,
    pub pitch_drop_ms: f32,
    pub fm_ratio: f32,
    pub fm_index: f32,
    /// Own decay for the FM index; 0 follows the amp envelope (legacy).
    pub fm_decay_ms: f32,
    /// Index floor when fm_decay_ms is set (0 = index fully decays).
    pub fm_sustain: f32,
    pub noise_mix: f32,
    pub noise_decay_ms: f32,
    pub noise_sustain: f32,
    pub noise_kind: NoiseKind,
    /// LFSR step rate in Hz; 0 advances every sample.
    pub noise_rate_hz: f32,
    /// Own noise filter path (bypasses the main filter when either is set).
    /// The noise HP is always 12 dB/oct; 0 disables that stage.
    pub noise_lp_hz: f32,
    pub noise_hp_hz: f32,
    pub karplus: bool,
    pub karplus_damping: f32,
    pub sub_mix: f32,
    pub delay_ms: f32,
    pub delay_mix: f32,
    pub delay_fb: f32,
    pub verb_mix: f32,
    pub chorus_mix: f32,
    pub chorus_rate_hz: f32,
    pub chorus_depth_ms: f32,
    pub pan: f32,
    pub gain: f32,
}

impl Default for VoiceParams {
    fn default() -> Self {
        Self {
            osc_a: OscKind::Sine,
            osc_b: None,
            osc_mix: 0.0,
            osc_b_shift_st: 0.0,
            tone_mix: 1.0,
            mono: false,
            pulse_width: 0.5,
            pwm_rate_hz: 0.0,
            pwm_depth: 0.0,
            ring_mix: 0.0,
            ring_hz: 50.0,
            detune_cents: 0.0,
            attack_ms: 3.0,
            decay_ms: 120.0,
            sustain_level: 0.7,
            release_ms: 120.0,
            cutoff_hz: 8000.0,
            resonance: 0.0,
            cutoff_env_st: 0.0,
            cutoff_env_ms: 100.0,
            hp_cutoff_hz: 0.0,
            keytrack: 0.0,
            drive: 0.0,
            crush_bits: 0.0,
            crush_rate_hz: 0.0,
            vibrato_rate_hz: 0.0,
            vibrato_cents: 0.0,
            vibrato_delay_ms: 0.0,
            tremolo_rate_hz: 0.0,
            tremolo_depth: 0.0,
            glide_ms: 0.0,
            glide_from_st: 0.0,
            pitch_drop_st: 0.0,
            pitch_drop_ms: 60.0,
            fm_ratio: 0.0,
            fm_index: 0.0,
            fm_decay_ms: 0.0,
            fm_sustain: 0.0,
            noise_mix: 0.0,
            noise_decay_ms: 40.0,
            noise_sustain: 0.0,
            noise_kind: NoiseKind::White,
            noise_rate_hz: 0.0,
            noise_lp_hz: 0.0,
            noise_hp_hz: 0.0,
            karplus: false,
            karplus_damping: 0.95,
            sub_mix: 0.0,
            delay_ms: 0.0,
            delay_mix: 0.0,
            delay_fb: 0.35,
            verb_mix: 0.0,
            chorus_mix: 0.0,
            chorus_rate_hz: 0.8,
            chorus_depth_ms: 3.0,
            pan: 0.0,
            gain: 0.7,
        }
    }
}

/// An optional second voice mixed under the main one (snare body + noise,
/// FM tine under an e-piano, ...).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubLayer {
    pub params: VoiceParams,
    pub offset_ms: f32,
    pub level: f32,
}

impl Default for SubLayer {
    fn default() -> Self {
        Self { params: VoiceParams::default(), offset_ms: 0.0, level: 0.5 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayeredVoice {
    pub main: VoiceParams,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub: Option<SubLayer>,
}

pub fn instrument_params(id: InstrumentId) -> LayeredVoice {
    LayeredVoice { main: main_params(id), sub: None }
}

fn main_params(id: InstrumentId) -> VoiceParams {
    let base = VoiceParams::default();
    match id {
        InstrumentId::Blip => VoiceParams { osc_a: OscKind::Sine, attack_ms: 2.0, decay_ms: 70.0, sustain_level: 0.3, release_ms: 60.0, cutoff_hz: 12000.0, gain: 0.65, ..base },
        InstrumentId::Bell => VoiceParams { osc_a: OscKind::Sine, attack_ms: 3.0, decay_ms: 350.0, sustain_level: 0.1, release_ms: 300.0, cutoff_hz: 9000.0, fm_ratio: 2.4, fm_index: 2.0, delay_ms: 90.0, delay_mix: 0.1, gain: 0.6, ..base },
        InstrumentId::Click => VoiceParams { osc_a: OscKind::Sine, attack_ms: 2.0, decay_ms: 40.0, sustain_level: 0.0, release_ms: 40.0, cutoff_hz: 8000.0, noise_mix: 0.8, noise_decay_ms: 12.0, gain: 0.7, ..base },
        InstrumentId::Kick => VoiceParams { osc_a: OscKind::Sine, attack_ms: 2.0, decay_ms: 140.0, sustain_level: 0.0, release_ms: 90.0, cutoff_hz: 1200.0, pitch_drop_st: 8.0, pitch_drop_ms: 60.0, noise_mix: 0.4, noise_decay_ms: 6.0, sub_mix: 0.5, gain: 0.85, ..base },
        InstrumentId::Hat => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, attack_ms: 2.0, decay_ms: 35.0, sustain_level: 0.0, release_ms: 35.0, cutoff_hz: 12000.0, noise_mix: 0.7, noise_decay_ms: 20.0, gain: 0.5, ..base },
        InstrumentId::Chirp => VoiceParams { osc_a: OscKind::Sine, osc_b: Some(OscKind::Square), osc_mix: 0.3, attack_ms: 2.0, decay_ms: 120.0, sustain_level: 0.3, release_ms: 100.0, cutoff_hz: 9000.0, glide_ms: 80.0, glide_from_st: -8.0, vibrato_rate_hz: 22.0, vibrato_cents: 20000.0, noise_mix: 0.25, noise_decay_ms: 40.0, crush_bits: 10.0, gain: 0.55, ..base },
        InstrumentId::Static => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, attack_ms: 2.0, decay_ms: 90.0, sustain_level: 0.2, release_ms: 80.0, cutoff_hz: 7000.0, noise_mix: 1.0, noise_decay_ms: 60.0, tremolo_rate_hz: 45.0, tremolo_depth: 0.6, crush_bits: 6.0, gain: 0.55, ..base },
        InstrumentId::Glitch => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.25, attack_ms: 2.0, decay_ms: 80.0, sustain_level: 0.2, release_ms: 70.0, cutoff_hz: 8000.0, pitch_drop_st: 4.0, pitch_drop_ms: 30.0, crush_bits: 5.0, drive: 0.1, gain: 0.55, ..base },
        InstrumentId::Square => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, attack_ms: 2.0, decay_ms: 90.0, sustain_level: 0.7, release_ms: 80.0, cutoff_hz: 11000.0, crush_bits: 9.0, drive: 0.05, gain: 0.55, ..base },
        InstrumentId::Triangle => VoiceParams { osc_a: OscKind::Tri, attack_ms: 3.0, decay_ms: 150.0, sustain_level: 0.6, release_ms: 120.0, cutoff_hz: 3000.0, sub_mix: 0.4, gain: 0.7, ..base },
        InstrumentId::Snare => VoiceParams { osc_a: OscKind::Tri, attack_ms: 2.0, decay_ms: 120.0, sustain_level: 0.1, release_ms: 100.0, cutoff_hz: 6000.0, noise_mix: 0.8, noise_decay_ms: 100.0, gain: 0.65, ..base },
        InstrumentId::Zap => VoiceParams { osc_a: OscKind::Saw, attack_ms: 2.0, decay_ms: 200.0, sustain_level: 0.05, release_ms: 120.0, cutoff_hz: 9000.0, pitch_drop_st: 35.0, pitch_drop_ms: 150.0, noise_mix: 0.25, noise_decay_ms: 25.0, gain: 0.6, ..base },
        InstrumentId::FmBass => VoiceParams { osc_a: OscKind::Sine, attack_ms: 3.0, decay_ms: 180.0, sustain_level: 0.5, release_ms: 150.0, cutoff_hz: 2500.0, fm_ratio: 1.0, fm_index: 1.5, drive: 0.35, sub_mix: 0.3, gain: 0.7, ..base },
        InstrumentId::Brass => VoiceParams { osc_a: OscKind::Saw, attack_ms: 5.0, decay_ms: 150.0, sustain_level: 0.6, release_ms: 120.0, cutoff_hz: 5000.0, fm_ratio: 1.0, fm_index: 1.0, drive: 0.1, detune_cents: 6.0, gain: 0.6, ..base },
        InstrumentId::Squelch => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, attack_ms: 2.0, decay_ms: 120.0, sustain_level: 0.2, release_ms: 100.0, cutoff_hz: 3000.0, resonance: 0.6, cutoff_env_st: 24.0, cutoff_env_ms: 90.0, drive: 0.1, gain: 0.6, ..base },
        InstrumentId::Tick => VoiceParams { osc_a: OscKind::Sine, attack_ms: 2.0, decay_ms: 35.0, sustain_level: 0.0, release_ms: 35.0, cutoff_hz: 10000.0, hp_cutoff_hz: 3000.0, noise_mix: 0.7, noise_decay_ms: 10.0, gain: 0.65, ..base },
        InstrumentId::Shimmer => VoiceParams { osc_a: OscKind::Sine, attack_ms: 3.0, decay_ms: 400.0, sustain_level: 0.1, release_ms: 350.0, cutoff_hz: 10000.0, fm_ratio: 2.4, fm_index: 2.0, chorus_mix: 0.35, chorus_rate_hz: 0.9, chorus_depth_ms: 3.5, gain: 0.55, ..base },
        InstrumentId::Pulse => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, pwm_rate_hz: 5.0, pwm_depth: 0.3, attack_ms: 2.0, decay_ms: 150.0, sustain_level: 0.5, release_ms: 120.0, cutoff_hz: 9000.0, gain: 0.55, ..base },
        InstrumentId::Robot => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, ring_mix: 0.7, ring_hz: 70.0, attack_ms: 3.0, decay_ms: 140.0, sustain_level: 0.4, release_ms: 120.0, cutoff_hz: 6000.0, drive: 0.15, gain: 0.6, ..base },
        InstrumentId::Riser => VoiceParams { osc_a: OscKind::Sine, attack_ms: 2.0, decay_ms: 100.0, sustain_level: 0.3, release_ms: 80.0, cutoff_hz: 10000.0, pitch_drop_st: -12.0, pitch_drop_ms: 120.0, gain: 0.6, ..base },
        InstrumentId::Lead => VoiceParams { osc_a: OscKind::Square, pulse_width: 0.5, osc_b: Some(OscKind::Square), osc_mix: 0.4, osc_b_shift_st: 12.0, attack_ms: 2.0, decay_ms: 120.0, sustain_level: 0.6, release_ms: 100.0, cutoff_hz: 10000.0, crush_bits: 10.0, detune_cents: 5.0, gain: 0.55, ..base },
        InstrumentId::Growl => VoiceParams { osc_a: OscKind::Sine, attack_ms: 3.0, decay_ms: 200.0, sustain_level: 0.5, release_ms: 150.0, cutoff_hz: 1800.0, resonance: 0.5, cutoff_env_st: 18.0, cutoff_env_ms: 70.0, fm_ratio: 1.0, fm_index: 1.8, drive: 0.4, sub_mix: 0.3, gain: 0.7, ..base },
        InstrumentId::Dub => VoiceParams { osc_a: OscKind::Tri, attack_ms: 3.0, decay_ms: 200.0, sustain_level: 0.4, release_ms: 180.0, cutoff_hz: 5000.0, delay_ms: 220.0, delay_mix: 0.25, delay_fb: 0.7, gain: 0.6, ..base },
        InstrumentId::Crack => VoiceParams { osc_a: OscKind::Tri, attack_ms: 2.0, decay_ms: 150.0, sustain_level: 0.15, release_ms: 120.0, cutoff_hz: 7000.0, noise_mix: 0.8, noise_decay_ms: 100.0, noise_sustain: 0.5, gain: 0.65, ..base },
    }
}

pub fn apply_tweaks_layered(base: &LayeredVoice, tweaks: &Tweaks) -> LayeredVoice {
    LayeredVoice { main: apply_tweaks(&base.main, tweaks), sub: base.sub.as_ref().map(|s| SubLayer { params: apply_tweaks(&s.params, tweaks), offset_ms: s.offset_ms, level: s.level }) }
}

pub fn apply_tweaks(base: &VoiceParams, tweaks: &Tweaks) -> VoiceParams {
    let mut params = *base;
    params.gain *= tweaks.level as f32 / 80.0;
    params.cutoff_hz *= 4.0_f32.powf((tweaks.brightness as f32 - 50.0) / 50.0);
    let decay_scale = 4.0_f32.powf((tweaks.decay as f32 - 50.0) / 50.0);
    params.decay_ms *= decay_scale;
    params.release_ms *= decay_scale;
    params.sustain_level = (params.sustain_level * tweaks.decay as f32 / 50.0).clamp(0.0, 1.0);
    params.detune_cents += tweaks.detune as f32 * 0.4;
    params.drive = (params.drive + tweaks.grit as f32 / 100.0 * 0.8).min(1.0);
    if tweaks.grit >= 60 {
        let bits = 12.0 - (tweaks.grit as f32 - 60.0) / 40.0 * 9.0;
        params.crush_bits = if params.crush_bits > 0.0 { params.crush_bits.min(bits) } else { bits };
    }
    params.pan = (tweaks.pan as f32 - 50.0) / 50.0;
    params.resonance = params.resonance.max(tweaks.reso as f32 / 100.0);
    params
}
