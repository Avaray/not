use not::engine::*;
use not::model::*;

const RATE: u32 = 22_050;

fn assert_clean(name: &str, buf: &[[f32; 2]]) {
    assert!(!buf.is_empty(), "{name}: empty render");
    for frame in buf {
        assert!(frame[0].is_finite() && frame[1].is_finite(), "{name}: non-finite sample");
    }
    assert!(peak(buf) <= 1.0, "{name}: peak above 1.0 after limiter");
    assert!(buf[0][0].abs() < 1e-6 && buf[0][1].abs() < 1e-6, "{name}: first sample not near zero");
    let last = buf[buf.len() - 1];
    assert!(last[0].abs() < 1e-6 && last[1].abs() < 1e-6, "{name}: last sample not near zero");
}

fn rms(buf: &[[f32; 2]]) -> f32 {
    let sum: f32 = buf.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum();
    (sum / (buf.len() * 2) as f32).sqrt()
}

#[test]
fn every_instrument_and_note_renders_clean_sound() {
    for instrument in InstrumentId::ALL {
        let (lo, hi) = instrument.note_range();
        for note in lo..=hi {
            let pad = Pad { instrument, note, tweaks: Tweaks::default(), voice: None, sound: None };
            let buf = render_pad(&pad, 0.4, RATE);
            let name = format!("{}:{note}", instrument.as_str());
            assert_clean(&name, &buf);
            assert!(rms(&buf) > 0.003, "{name}: silence (rms {})", rms(&buf));
            assert!(peak(&buf) > 0.02, "{name}: no audible attack");
            assert!(buf.len() as f32 / RATE as f32 <= NOTE_MAX_SEC + 0.01, "{name}: note too long");
        }
    }
}

#[test]
fn render_is_deterministic() {
    let pad = Pad { instrument: InstrumentId::Kick, note: 36, tweaks: Tweaks { grit: 80, ..Tweaks::default() }, voice: None, sound: None };
    let a = render_pad(&pad, 0.4, RATE);
    let b = render_pad(&pad, 0.4, RATE);
    assert_eq!(a, b);
}

#[test]
fn knob_extremes_stay_clean() {
    for instrument in InstrumentId::ALL {
        for tweaks in [Tweaks { level: 0, brightness: 0, decay: 0, detune: 0, grit: 0, pan: 0, reso: 0 }, Tweaks { level: 100, brightness: 100, decay: 100, detune: 100, grit: 100, pan: 100, reso: 100 }, Tweaks { level: 100, brightness: 0, decay: 100, detune: 0, grit: 100, pan: 0, reso: 100 }] {
            let (lo, hi) = instrument.note_range();
            let pad = Pad { instrument, note: (lo + hi) / 2, tweaks, voice: None, sound: None };
            let buf = render_pad(&pad, 0.4, RATE);
            assert_clean(&format!("{}:{tweaks:?}", instrument.as_str()), &buf);
        }
    }
}

#[test]
fn melody_mixes_events_within_limits() {
    let pads = (0..12).map(|i| Pad { instrument: InstrumentId::ALL[i % InstrumentId::ALL.len()], note: 60 + (i as u8 % 12), tweaks: Tweaks::default(), voice: None, sound: None }).collect();
    let body = MelodyBody { description: String::new(), tempo: 140, volume: 1.0, repeat: Repeat::default(), kit: Kit { grid: [3, 4], pads }, events: vec![Event { start: 0, len: 24, pad: 0 }, Event { start: 12, len: 24, pad: 1 }, Event { start: 48, len: 96, pad: 5 }], track_meta: Default::default(), tracks_shown: 0 };
    let a = render_melody(&body, RATE);
    let b = render_melody(&body, RATE);
    assert_eq!(a, b);
    assert_clean("melody", &a);
    assert!(rms(&a) > 0.003);
    assert!(a.len() as f32 / RATE as f32 <= MELODY_MAX_SEC + 0.01);
    assert!(a.len() as f32 / RATE as f32 >= 0.025);
}

#[test]
fn wav_output_is_valid_stereo() {
    let pad = Pad { instrument: InstrumentId::Blip, note: 72, tweaks: Tweaks::default(), voice: None, sound: None };
    let buf = render_pad(&pad, 0.2, 44_100);
    let bytes = encode_wav_16(&buf, 44_100);
    let mut reader = hound::WavReader::new(std::io::Cursor::new(bytes)).unwrap();
    let spec = reader.spec();
    assert_eq!((spec.channels, spec.sample_rate, spec.bits_per_sample), (2, 44_100, 16));
    assert_eq!(reader.samples::<i16>().count(), buf.len() * 2);
}

fn chan_rms(buf: &[[f32; 2]], ch: usize) -> f32 {
    let sum: f32 = buf.iter().map(|f| f[ch] * f[ch]).sum();
    (sum / buf.len() as f32).sqrt()
}

#[test]
fn pitch_drop_polarity_changes_sound() {
    let base = instrument_params(InstrumentId::Blip).main;
    let mut down = base;
    down.pitch_drop_st = 12.0;
    let mut up = base;
    up.pitch_drop_st = -12.0;
    let a = render_note(&down, 440.0, 0.3, RATE, 7);
    let b = render_note(&up, 440.0, 0.3, RATE, 7);
    assert_ne!(a, b, "rise must differ from drop");
    assert_clean("drop", &a);
    assert_clean("rise", &b);
}

#[test]
fn pan_moves_energy_between_channels() {
    let mut hard_left = instrument_params(InstrumentId::Square).main;
    hard_left.pan = -1.0;
    let mut hard_right = instrument_params(InstrumentId::Square).main;
    hard_right.pan = 1.0;
    let a = render_note(&hard_left, 440.0, 0.3, RATE, 9);
    let b = render_note(&hard_right, 440.0, 0.3, RATE, 9);
    assert!(chan_rms(&a, 0) > chan_rms(&a, 1) * 10.0, "hard left must mute right");
    assert!(chan_rms(&b, 1) > chan_rms(&b, 0) * 10.0, "hard right must mute left");
}

#[test]
fn new_voice_params_change_output() {
    type Tweak = Box<dyn Fn(&mut VoiceParams)>;
    let cases: Vec<(&str, InstrumentId, Tweak)> = vec![
        ("hp", InstrumentId::Kick, Box::new(|p| p.hp_cutoff_hz = 800.0)),
        ("bshift", InstrumentId::Chirp, Box::new(|p| p.osc_b_shift_st = 12.0)),
        (
            "ring",
            InstrumentId::Blip,
            Box::new(|p| {
                p.ring_mix = 0.8;
                p.ring_hz = 90.0;
            }),
        ),
        (
            "pwm",
            InstrumentId::Square,
            Box::new(|p| {
                p.pwm_rate_hz = 6.0;
                p.pwm_depth = 0.3;
            }),
        ),
        ("sustain", InstrumentId::Snare, Box::new(|p| p.noise_sustain = 0.5)),
        ("delayfb", InstrumentId::Bell, Box::new(|p| p.delay_fb = 0.8)),
        ("reso", InstrumentId::FmBass, Box::new(|p| p.resonance = 0.7)),
        (
            "filterenv",
            InstrumentId::Brass,
            Box::new(|p| {
                p.cutoff_env_st = 24.0;
                p.cutoff_env_ms = 80.0;
            }),
        ),
        ("chorus", InstrumentId::Bell, Box::new(|p| p.chorus_mix = 0.4)),
    ];
    for (name, id, tweak) in cases {
        let base = instrument_params(id).main;
        let mut altered = base;
        tweak(&mut altered);
        let a = render_note(&base, 440.0, 0.4, RATE, 11);
        let mut b = render_note(&altered, 440.0, 0.4, RATE, 11);
        assert_ne!(a, b, "{name} must alter the render");
        limit(&mut b, RATE);
        assert_clean(name, &b);
    }
}

#[test]
fn master_bus_tames_hot_signal() {
    let mut buf = vec![[2.0, -2.0]; 4410];
    limit(&mut buf, 44_100);
    assert!(peak(&buf) <= 1.0);
    assert!(buf.iter().all(|f| f[0].is_finite() && f[1].is_finite()));
}

#[test]
fn master_bus_makeup_raises_quiet_signal() {
    let buf: Vec<[f32; 2]> = (0..4410)
        .map(|i| {
            let s = (i as f32 * 440.0 * std::f32::consts::TAU / 44_100.0).sin() * 0.1;
            [s, s]
        })
        .collect();
    let before = rms(&buf);
    let mut out = buf.clone();
    limit(&mut out, 44_100);
    assert!(rms(&out) > before * 1.2, "makeup must lift quiet signals");
}

#[test]
fn decay_knob_scales_sustain_and_is_neutral_at_50() {
    let base = instrument_params(InstrumentId::Square).main;
    let neutral = apply_tweaks(&base, &Tweaks::default());
    assert_eq!(neutral.sustain_level, base.sustain_level);
    assert_eq!(neutral.decay_ms, base.decay_ms);
    let plucked = apply_tweaks(&base, &Tweaks { decay: 0, ..Tweaks::default() });
    assert_eq!(plucked.sustain_level, 0.0);
    let mk = |decay| Pad { instrument: InstrumentId::Square, note: 72, tweaks: Tweaks { decay, ..Tweaks::default() }, voice: None, sound: None };
    // fixed sustain window: buffers differ in length (release tail scales with decay)
    let sus = |buf: &[[f32; 2]]| {
        let (a, b) = ((0.3 * RATE as f32) as usize, (0.6 * RATE as f32) as usize);
        rms(&buf[a..b])
    };
    let mid = render_pad(&mk(50), 0.8, RATE);
    let short = render_pad(&mk(0), 0.8, RATE);
    let long = render_pad(&mk(100), 0.8, RATE);
    assert!(sus(&short) < 0.3 * sus(&mid), "decay 0 must audibly shorten the tail");
    assert!(sus(&long) > sus(&mid), "decay 100 must lift the tail");
    assert!(peak(&short) > 0.02, "decay 0 must keep the attack");
}

#[test]
fn delay_and_reverb_tails_decay_before_the_end_fade() {
    // Tails must die out on their own; the 10 ms end fade only removes clicks.
    let dub = instrument_params(InstrumentId::Dub).main;
    let verb_bell = VoiceParams { verb_mix: 0.25, ..instrument_params(InstrumentId::Bell).main };
    for (name, params) in [("dub", dub), ("verb-bell", verb_bell)] {
        let buf = render_note(&params, 440.0, 0.3, RATE, 7);
        let peak = buf.iter().map(|f| f[0].abs().max(f[1].abs())).fold(0.0f32, f32::max);
        assert!(peak > 0.01, "{name}: render too quiet to judge tails");
        let fade = (0.01 * RATE as f32) as usize;
        let probe = &buf[..buf.len() - fade];
        let window = (0.05 * RATE as f32) as usize;
        let tail = &probe[probe.len().saturating_sub(window)..];
        let ratio = rms(tail) / peak;
        assert!(ratio < 0.01, "{name}: tail still hot before end fade (ratio {ratio:.4})");
    }
}

/// Mean absolute sample-to-sample jump: a crude brightness meter.
fn hf_energy(buf: &[[f32; 2]]) -> f32 {
    buf.windows(2).map(|w| (w[1][0] - w[0][0]).abs()).sum::<f32>() / buf.len() as f32
}

#[test]
fn vibrato_depth_is_measured_in_cents() {
    // One octave of vibrato: the peak must read ~880 Hz, the trough ~220 Hz.
    let p = VoiceParams { vibrato_cents: 1200.0, vibrato_rate_hz: 5.0, vibrato_delay_ms: 0.0, attack_ms: 1.0, sustain_level: 1.0, release_ms: 10.0, ..VoiceParams::default() };
    let buf = render_note(&p, 440.0, 0.5, RATE, 7);
    let freq_at = |t: f32| {
        let c = (t * RATE as f32) as usize;
        let w = (0.015 * RATE as f32) as usize;
        let mut crosses = vec![];
        for i in c.saturating_sub(w)..(c + w).min(buf.len() - 1) {
            if buf[i][0] <= 0.0 && buf[i + 1][0] > 0.0 {
                crosses.push(i);
            }
        }
        assert!(crosses.len() >= 2, "no zero crossings near t={t}");
        let gaps: Vec<usize> = crosses.windows(2).map(|w| w[1] - w[0]).collect();
        RATE as f32 / (gaps.iter().sum::<usize>() as f32 / gaps.len() as f32)
    };
    let peak = freq_at(0.25); // vibrato sine at +1, ramp finished
    let trough = freq_at(0.35); // vibrato sine at -1
    assert!((peak - 880.0).abs() < 90.0, "vibrato peak reads {peak:.0} Hz, want ~880");
    assert!((trough - 220.0).abs() < 30.0, "vibrato trough reads {trough:.0} Hz, want ~220");
}

#[test]
fn chirp_keeps_accepted_sound_via_staged_vibrato_value() {
    // 200 pre-fix units were semitones in disguise; the same sound is 20000 cents.
    let p = instrument_params(InstrumentId::Chirp).main;
    assert_eq!(p.vibrato_cents, 20_000.0);
    let buf = render_note(&p, 880.0, 0.4, RATE, 3);
    assert_clean("chirp", &buf);
}

#[test]
fn sub_layer_stacks_optional_second_voice() {
    let mut v = instrument_params(InstrumentId::Square);
    assert!(v.sub.is_none());
    let solo = render_layered(&v, 440.0, 0.3, RATE, 5);
    assert_eq!(solo, render_note(&v.main, 440.0, 0.3, RATE, 5), "voice without sub must equal plain render");
    let mut sub_params = v.main;
    sub_params.osc_a = OscKind::Sine;
    v.sub = Some(SubLayer { params: sub_params, offset_ms: 0.0, level: 0.5 });
    let stacked = render_layered(&v, 440.0, 0.3, RATE, 5);
    assert_ne!(solo, stacked, "sub layer must change the render");
    assert!(rms(&stacked) > rms(&solo), "unison sine layer must add energy");
    let mut capped = stacked.clone();
    limit(&mut capped, RATE);
    assert_clean("sublayer", &capped);
    v.sub.as_mut().unwrap().offset_ms = 30.0;
    let flammed = render_layered(&v, 440.0, 0.3, RATE, 5);
    assert_ne!(stacked, flammed, "sub offset must delay the layer");
    assert!(flammed.len() >= stacked.len(), "offset must not truncate the render");
}

#[test]
fn fm_index_decay_is_independent_from_amp() {
    let mut bright = instrument_params(InstrumentId::Bell).main;
    bright.decay_ms = 5000.0;
    bright.sustain_level = 1.0;
    bright.release_ms = 200.0;
    bright.delay_mix = 0.0;
    bright.fm_decay_ms = 30.0;
    bright.fm_sustain = 0.0;
    let mut legacy = bright;
    legacy.fm_decay_ms = 0.0; // legacy: index follows the amp envelope
    let a = render_note(&bright, 440.0, 0.5, RATE, 7);
    let b = render_note(&legacy, 440.0, 0.5, RATE, 7);
    assert_ne!(a, b);
    let (s, e) = ((0.3 * RATE as f32) as usize, (0.45 * RATE as f32) as usize);
    assert!(rms(&a[s..e]) > 0.01, "test window must not be silent");
    assert!(hf_energy(&a[s..e]) < hf_energy(&b[s..e]), "fast FM decay must mellow the tail");
}

#[test]
fn lfsr_noise_is_periodic_unlike_white() {
    let mk = |kind| VoiceParams { tone_mix: 0.0, noise_mix: 1.0, noise_decay_ms: 5000.0, noise_sustain: 1.0, noise_kind: kind, sustain_level: 1.0, release_ms: 10.0, ..VoiceParams::default() };
    let short = render_note(&mk(NoiseKind::LfsrShort), 440.0, 0.3, RATE, 7);
    let white = render_note(&mk(NoiseKind::White), 440.0, 0.3, RATE, 7);
    let long = render_note(&mk(NoiseKind::LfsrLong), 440.0, 0.3, RATE, 7);
    assert_ne!(short, white);
    assert_ne!(long, white);
    assert_eq!(long, render_note(&mk(NoiseKind::LfsrLong), 440.0, 0.3, RATE, 7), "LFSR must be deterministic");
    // Normalized autocorrelation at the NES short-mode period (93 samples).
    let ac = |buf: &[[f32; 2]], lag: usize| {
        let n = buf.len() - lag;
        let (mut num, mut den) = (0.0, 0.0);
        for i in 0..n {
            num += buf[i][0] * buf[i + lag][0];
            den += buf[i][0] * buf[i][0];
        }
        num / den
    };
    assert!(ac(&short, 93) > 0.9, "short LFSR must repeat every 93 samples");
    assert!(ac(&white, 93).abs() < 0.1, "white noise must not correlate at lag 93");
}

#[test]
fn crush_rate_holds_samples_between_steps() {
    let mut stepped = instrument_params(InstrumentId::Blip).main;
    stepped.crush_rate_hz = 1000.0;
    let a = render_note(&stepped, 440.0, 0.3, RATE, 7);
    stepped.crush_rate_hz = 0.0;
    let b = render_note(&stepped, 440.0, 0.3, RATE, 7);
    assert_ne!(a, b);
    let flat = |buf: &[[f32; 2]]| buf.windows(2).filter(|w| w[0][0] == w[1][0]).count() as f32 / buf.len() as f32;
    assert!(flat(&a) > 0.8, "downsampled render must hold most samples");
    assert!(flat(&b) < 0.1, "smooth render must not hold samples");
}

#[test]
fn mono_collapses_stereo_exactly() {
    let mut p = instrument_params(InstrumentId::Square).main;
    p.pan = 0.5;
    p.mono = false;
    let stereo = render_note(&p, 440.0, 0.3, RATE, 7);
    assert!(stereo.iter().any(|f| f[0] != f[1]), "test voice must be stereo without mono");
    p.mono = true;
    let buf = render_note(&p, 440.0, 0.3, RATE, 7);
    assert!(buf.iter().all(|f| f[0] == f[1]), "mono must render identical channels");
    assert_eq!(buf, render_note(&p, 440.0, 0.3, RATE, 7), "mono must stay deterministic");
}

#[test]
fn noise_filter_path_bypasses_dark_main_filter() {
    let mut p = instrument_params(InstrumentId::Snare).main;
    p.cutoff_hz = 800.0;
    p.resonance = 0.0;
    p.noise_hp_hz = 1000.0;
    let split = render_note(&p, 180.0, 0.3, RATE, 7);
    p.noise_hp_hz = 0.0; // legacy: noise shares the dark main filter
    let mixed = render_note(&p, 180.0, 0.3, RATE, 7);
    assert_ne!(split, mixed);
    // Noise lives in the first 100 ms; compare brightness there.
    let (s, e) = (0, (0.1 * RATE as f32) as usize);
    assert!(hf_energy(&split[s..e]) > 0.001, "split noise must stay audible");
    assert!(hf_energy(&split[s..e]) > 3.0 * hf_energy(&mixed[s..e]), "split noise must bypass the dark main filter");
}

#[test]
fn custom_pad_voice_renders_deterministically() {
    let classic = Pad { instrument: InstrumentId::Bell, note: 72, tweaks: Tweaks::default(), voice: None, sound: None };
    let custom = Pad { instrument: InstrumentId::Bell, note: 72, tweaks: Tweaks::default(), voice: Some(LayeredVoice { main: VoiceParams { fm_ratio: 3.5, fm_index: 2.0, ..VoiceParams::default() }, sub: None }), sound: None };
    let a = render_pad(&classic, 0.4, RATE);
    let b = render_pad(&custom, 0.4, RATE);
    assert_ne!(a, b, "custom voice must override the baked-in instrument");
    assert_eq!(b, render_pad(&custom, 0.4, RATE), "custom render must be deterministic");
    assert_clean("custom", &b);
    assert!(rms(&b) > 0.003, "custom voice must be audible");
}

#[test]
fn pan_and_reso_knobs_map_to_params() {
    let base = instrument_params(InstrumentId::Blip).main;
    let neutral = apply_tweaks(&base, &Tweaks::default());
    assert_eq!(neutral.pan, 0.0);
    assert_eq!(neutral.resonance, 0.0);
    let edged = apply_tweaks(&base, &Tweaks { pan: 0, reso: 80, ..Tweaks::default() });
    assert_eq!(edged.pan, -1.0);
    assert!((edged.resonance - 0.8).abs() < 1e-6);
}
