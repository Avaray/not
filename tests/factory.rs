use not::engine::*;
use not::model::*;

fn end_sec(body: &MelodyBody) -> f32 {
    body.events.iter().map(|e| (e.start + e.len) as f32 * 60.0 / body.tempo.max(1) as f32 / 96.0).fold(0.0, f32::max)
}

#[test]
fn factory_counts() {
    let factory = Factory::embedded();
    assert_eq!(factory.melodies.len(), 12 + 372);
    assert_eq!(factory.presets.len(), 6);
    assert_eq!(factory.sounds.len(), 14);
}

#[test]
fn factory_melodies_strict_valid_and_sized() {
    for (name, body) in &Factory::embedded().melodies {
        let problems = check_melody_strict(name, body);
        assert!(problems.is_empty(), "{name}: {problems:?}");
        assert!(!body.events.is_empty(), "{name}: no events");
        assert!((1.0..=3.0).contains(&(end_sec(body) + 1.0)), "{name}: duration out of 1-3s");
    }
}

#[test]
fn factory_sounds_and_presets_valid() {
    let factory = Factory::embedded();
    for (name, sound) in &factory.sounds {
        let pad = Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks };
        assert!(check_pad_strict(name, &pad).is_empty(), "{name} invalid");
    }
    for (name, preset) in &factory.presets {
        let kit = Kit { grid: preset.grid, pads: preset.pads.clone() };
        assert!(check_kit_strict(name, &kit).is_empty(), "{name} invalid");
    }
}

#[test]
fn factory_melodies_render_clean() {
    for (name, body) in &Factory::embedded().melodies {
        let buf = render_melody(body, 22_050);
        assert!(!buf.is_empty(), "{name}: empty render");
        for frame in &buf {
            assert!(frame[0].is_finite() && frame[1].is_finite(), "{name}: non-finite sample");
        }
        assert!(peak(&buf) <= 1.0, "{name}: peak above 1.0");
        let secs = buf.len() as f32 / 22_050.0;
        assert!((0.9..=3.2).contains(&secs), "{name}: rendered {secs:.2}s");
        let sum: f32 = buf.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum();
        let rms = (sum / (buf.len() * 2) as f32).sqrt();
        assert!(rms > 0.003, "{name}: silence (rms {rms})");
    }
}
