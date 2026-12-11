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
        for tweaks in [Tweaks { level: 0, brightness: 0, decay: 0, detune: 0, grit: 0 }, Tweaks { level: 100, brightness: 100, decay: 100, detune: 100, grit: 100 }, Tweaks { level: 100, brightness: 0, decay: 100, detune: 0, grit: 100 }] {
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
    let body = MelodyBody { description: String::new(), tempo: 140, volume: 1.0, repeat: Repeat::default(), kit: Kit { grid: [3, 4], pads }, events: vec![Event { start: 0, len: 24, pad: 0 }, Event { start: 12, len: 24, pad: 1 }, Event { start: 48, len: 96, pad: 5 }] };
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
