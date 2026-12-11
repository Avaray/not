use crate::engine::osc::*;
use crate::engine::params::{OscKind, VoiceParams};
use crate::engine::render::NOTE_MAX_SEC;

pub fn render_note(params: &VoiceParams, freq: f32, note_sec: f32, sample_rate: u32, seed: u64) -> Vec<[f32; 2]> {
    let sr = sample_rate as f32;
    let attack = params.attack_ms.max(2.0) / 1000.0;
    let release = params.release_ms.max(5.0) / 1000.0;
    let tail = release * 4.0 + params.delay_ms / 1000.0 * 2.0 + params.verb_mix * 0.5 + 0.02;
    let total = (note_sec + tail).min(NOTE_MAX_SEC);
    let n = ((total * sr) as usize).max(1);
    let mut out = vec![[0.0; 2]; n];
    let mut rng = SplitMix64::new(seed);

    let string = if params.karplus { Some(render_karplus(freq, n, sample_rate, params.karplus_damping, &mut rng)) } else { None };
    let cutoff = (params.cutoff_hz * (freq / 440.0).powf(params.keytrack)).min(sr * 0.45);
    let lp_coeff = 1.0 - (-2.0 * std::f32::consts::PI * cutoff / sr).exp();

    let delay_len = ((params.delay_ms / 1000.0 * sr) as usize).max(1);
    let mut delay_l = vec![0.0; delay_len];
    let mut delay_r = vec![0.0; delay_len];
    let mut comb_l = [vec![0.0; (0.029 * sr) as usize], vec![0.0; (0.037 * sr) as usize]];
    let mut comb_r = [vec![0.0; (0.033 * sr) as usize], vec![0.0; (0.041 * sr) as usize]];

    let attack_len = attack.min(note_sec);
    let decay_tau = (params.decay_ms / 1000.0 / 3.0).max(1e-4);
    let release_tau = (release / 3.0).max(1e-4);
    let sustain = params.sustain_level;
    let env_at_release = sustain + (1.0 - sustain) * (-(note_sec - attack_len).max(0.0) / decay_tau).exp();

    let dt = freq / sr;
    let detune_ratio = 2.0_f32.powf(params.detune_cents / 1200.0);
    let mut phase_l = 0.0;
    let mut phase_r = 0.0;
    let mut phase_fm = 0.0;
    let mut lp_l = 0.0;
    let mut lp_r = 0.0;
    let mut delay_pos = 0;
    let mut comb_pos = [0, 0, 0, 0];

    for (i, frame) in out.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let env = if t < attack_len {
            t / attack_len.max(1e-6)
        } else if t < note_sec {
            sustain + (1.0 - sustain) * (-(t - attack_len) / decay_tau).exp()
        } else {
            env_at_release * (-(t - note_sec) / release_tau).exp()
        };

        let vib_ramp = ((t * 1000.0 - params.vibrato_delay_ms) / 100.0).clamp(0.0, 1.0);
        let vib = (t * params.vibrato_rate_hz * 2.0 * std::f32::consts::PI).sin() * params.vibrato_cents * vib_ramp;
        let glide = params.glide_from_st * (-t / (params.glide_ms / 1000.0 / 4.0).max(1e-4)).exp();
        let drop = params.pitch_drop_st * (-t / (params.pitch_drop_ms / 1000.0 / 3.0).max(1e-4)).exp();
        let ratio = 2.0_f32.powf((vib + glide + drop) / 12.0);

        phase_fm = (phase_fm + freq * params.fm_ratio.max(1e-6) / sr) % 1.0;
        let fm = if params.fm_index > 0.0 { sine(phase_fm) * params.fm_index * env } else { 0.0 };
        let step = dt * ratio;
        phase_l = (phase_l + step / detune_ratio.sqrt()) % 1.0;
        phase_r = (phase_r + step * detune_ratio.sqrt()) % 1.0;

        let osc = |phase: f32| -> f32 {
            if let Some(string) = &string {
                return string[i];
            }
            let a = osc_sample(params.osc_a, phase, dt, params.pulse_width, fm);
            match params.osc_b {
                Some(kind) => a * (1.0 - params.osc_mix) + osc_sample(kind, phase, dt, params.pulse_width, fm) * params.osc_mix,
                None => a,
            }
        };
        let mut left = osc(phase_l);
        let mut right = osc(phase_r);

        if params.sub_mix > 0.0 {
            let sub = sine(phase_l * 0.5) * params.sub_mix;
            left += sub;
            right += sub;
        }
        if params.noise_mix > 0.0 {
            let noise_env = (-t / (params.noise_decay_ms / 1000.0).max(1e-4)).exp();
            let noise = rng.next_bipolar() * params.noise_mix * noise_env;
            left += noise;
            right += rng.next_bipolar() * params.noise_mix * noise_env;
        }
        left *= env;
        right *= env;

        lp_l += lp_coeff * (left - lp_l);
        lp_r += lp_coeff * (right - lp_r);
        left = lp_l * (1.0 - params.resonance * 0.5) + (left - lp_l) * params.resonance * 0.5;
        right = lp_r * (1.0 - params.resonance * 0.5) + (right - lp_r) * params.resonance * 0.5;

        if params.drive > 0.0 {
            left = (left * (1.0 + params.drive * 6.0)).tanh() / (1.0 + params.drive * 1.5);
            right = (right * (1.0 + params.drive * 6.0)).tanh() / (1.0 + params.drive * 1.5);
        }
        if params.crush_bits > 0.0 {
            let levels = 2.0_f32.powf(params.crush_bits.max(2.0)) * 0.5;
            left = (left * levels).round() / levels;
            right = (right * levels).round() / levels;
        }
        if params.tremolo_depth > 0.0 {
            let trem = 1.0 - params.tremolo_depth * 0.5 * (1.0 + (t * params.tremolo_rate_hz * 2.0 * std::f32::consts::PI).sin());
            left *= trem;
            right *= trem;
        }
        left *= params.gain;
        right *= params.gain;

        if params.delay_mix > 0.0 {
            let from_r = delay_r[delay_pos];
            let from_l = delay_l[delay_pos];
            delay_l[delay_pos] = left + from_r * 0.35;
            delay_r[delay_pos] = right + from_l * 0.35;
            left += from_r * params.delay_mix;
            right += from_l * params.delay_mix;
            delay_pos = (delay_pos + 1) % delay_len;
        }
        if params.verb_mix > 0.0 {
            let v0 = comb_tick(&mut comb_l[0], &mut comb_pos[0], left);
            let v1 = comb_tick(&mut comb_l[1], &mut comb_pos[1], left);
            let v2 = comb_tick(&mut comb_r[0], &mut comb_pos[2], right);
            let v3 = comb_tick(&mut comb_r[1], &mut comb_pos[3], right);
            left += (v0 + v1) * 0.15 * params.verb_mix;
            right += (v2 + v3) * 0.15 * params.verb_mix;
        }

        frame[0] = left;
        frame[1] = right;
    }

    let fade = ((0.01 * sr) as usize).min(n);
    for (i, frame) in out.iter_mut().enumerate().take(fade) {
        let k = i as f32 / fade as f32;
        frame[0] *= k;
        frame[1] *= k;
    }
    for (i, frame) in out.iter_mut().rev().enumerate().take(fade) {
        let k = i as f32 / fade as f32;
        frame[0] *= k;
        frame[1] *= k;
    }
    out
}

fn comb_tick(comb: &mut [f32], pos: &mut usize, input: f32) -> f32 {
    let idx = *pos % comb.len();
    let val = comb[idx];
    comb[idx] = input + val * 0.72;
    *pos += 1;
    val
}

fn osc_sample(kind: OscKind, phase: f32, dt: f32, width: f32, fm: f32) -> f32 {
    let phase = (phase + fm * 0.1) % 1.0;
    match kind {
        OscKind::Sine => sine(phase),
        OscKind::Tri => tri(phase),
        OscKind::Saw => saw_blep(phase, dt),
        OscKind::Square => square_blep(phase, dt, width.clamp(0.05, 0.95)),
    }
}

fn render_karplus(freq: f32, len: usize, sample_rate: u32, damping: f32, rng: &mut SplitMix64) -> Vec<f32> {
    let period = ((sample_rate as f32 / freq).round() as usize).clamp(2, len.max(2));
    let mut line: Vec<f32> = (0..period).map(|_| rng.next_bipolar()).collect();
    let mut out = Vec::with_capacity(len);
    let mut pos = 0;
    for _ in 0..len {
        let next = (pos + 1) % period;
        let sample = line[pos];
        line[pos] = damping * 0.5 * (line[pos] + line[next]);
        out.push(sample);
        pos = next;
    }
    out
}
