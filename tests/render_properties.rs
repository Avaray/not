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
            let pad = Pad { instrument, note, tweaks: Tweaks::default() };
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
    let pad = Pad { instrument: InstrumentId::Kick, note: 36, tweaks: Tweaks { grit: 80, ..Tweaks::default() } };
    let a = render_pad(&pad, 0.4, RATE);
    let b = render_pad(&pad, 0.4, RATE);
    assert_eq!(a, b);
}

#[test]
fn knob_extremes_stay_clean() {
    for instrument in InstrumentId::ALL {
        for tweaks in [Tweaks { level: 0, brightness: 0, decay: 0, detune: 0, grit: 0, pan: 0, reso: 0 }, Tweaks { level: 100, brightness: 100, decay: 100, detune: 100, grit: 100, pan: 100, reso: 100 }, Tweaks { level: 100, brightness: 0, decay: 100, detune: 0, grit: 100, pan: 0, reso: 100 }] {
            let (lo, hi) = instrument.note_range();
            let pad = Pad { instrument, note: (lo + hi) / 2, tweaks };
            let buf = render_pad(&pad, 0.4, RATE);
            assert_clean(&format!("{}:{tweaks:?}", instrument.as_str()), &buf);
        }
    }
}

#[test]
fn melody_mixes_events_within_limits() {
    let pads = (0..12).map(|i| Pad { instrument: InstrumentId::ALL[i % InstrumentId::ALL.len()], note: 60 + (i as u8 % 12), tweaks: Tweaks::default() }).collect();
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
    let pad = Pad { instrument: InstrumentId::Blip, note: 72, tweaks: Tweaks::default() };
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
    let base = instrument_params(InstrumentId::Blip);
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
    let mut hard_left = instrument_params(InstrumentId::Square);
    hard_left.pan = -1.0;
    let mut hard_right = instrument_params(InstrumentId::Square);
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
        let base = instrument_params(id);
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
    let base = instrument_params(InstrumentId::Square);
    let neutral = apply_tweaks(&base, &Tweaks::default());
    assert_eq!(neutral.sustain_level, base.sustain_level);
    assert_eq!(neutral.decay_ms, base.decay_ms);
    let plucked = apply_tweaks(&base, &Tweaks { decay: 0, ..Tweaks::default() });
    assert_eq!(plucked.sustain_level, 0.0);
    let mk = |decay| Pad { instrument: InstrumentId::Square, note: 72, tweaks: Tweaks { decay, ..Tweaks::default() } };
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
    let dub = instrument_params(InstrumentId::Dub);
    let verb_bell = VoiceParams { verb_mix: 0.25, ..instrument_params(InstrumentId::Bell) };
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

#[test]
fn pan_and_reso_knobs_map_to_params() {
    let base = instrument_params(InstrumentId::Blip);
    let neutral = apply_tweaks(&base, &Tweaks::default());
    assert_eq!(neutral.pan, 0.0);
    assert_eq!(neutral.resonance, 0.0);
    let edged = apply_tweaks(&base, &Tweaks { pan: 0, reso: 80, ..Tweaks::default() });
    assert_eq!(edged.pan, -1.0);
    assert!((edged.resonance - 0.8).abs() < 1e-6);
}
