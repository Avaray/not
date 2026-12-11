//! One-shot generator for the factory library (`assets/factory/`).
//! Run with `cargo run --example generate_factory`. Every entry is strictly
//! validated before writing, so a bad definition fails loudly here instead
//! of shipping a broken asset.
//!
//! The library grows in small reviewed batches. Batch 1 is the Nothing Phone
//! style palette: minimalist retro-futuristic blips, FM bells, clicks, dry
//! 606-style kick and hat, modem chirps, data static and bit-crush glitch.
//! Batch 2 is Classic Nintendo NES chiptune: bright square lead, triangle
//! bass and noise percussion. Batch 3 is loud mechanical arcade: laser zap,
//! bass thump march, coin ka-ching and noise explosion. Batch 4 is 16-bit FM
//! synthesis: FM bass, brass stabs and glassy FM bells.

use not::model::*;
use std::collections::BTreeMap;

const SCALE: [i32; 12] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19];

fn kit(inst: InstrumentId, base: u8, scale: [i32; 12]) -> Kit {
    let pads = scale.into_iter().map(|off| Pad { instrument: inst, note: (base as i32 + off) as u8, tweaks: Tweaks::default() }).collect();
    Kit { grid: [3, 4], pads }
}

fn mix(defs: [(InstrumentId, u8); 12]) -> Kit {
    let pads = defs.into_iter().map(|(instrument, note)| Pad { instrument, note, tweaks: Tweaks::default() }).collect();
    Kit { grid: [3, 4], pads }
}

fn ev(pad: usize, start_beats: f32, len_beats: f32) -> Event {
    Event { start: (start_beats * 96.0).round() as u32, len: (len_beats * 96.0).round().max(1.0) as u32, pad }
}

fn melody(name: &str, description: &str, tempo: u32, kit: Kit, events: Vec<Event>) -> (String, MelodyBody) {
    let body = MelodyBody { description: description.to_string(), tempo, volume: 1.0, repeat: Repeat::default(), kit, events };
    let problems = check_melody_strict(name, &body);
    assert!(problems.is_empty(), "{name}: {problems:?}");
    let end_sec = body.events.iter().map(|e| (e.start + e.len) as f32 * 60.0 / tempo as f32 / 96.0).fold(0.0, f32::max);
    assert!((1.0..=3.0).contains(&(end_sec + 1.0)), "{name}: duration out of 1-3s");
    (name.to_string(), body)
}

fn melodies() -> BTreeMap<String, MelodyBody> {
    use InstrumentId::*;
    let nkit = mix([(Click, 84), (Blip, 96), (Blip, 93), (Blip, 91), (Bell, 88), (Bell, 84), (Kick, 36), (Hat, 108), (Chirp, 91), (Static, 72), (Glitch, 84), (Blip, 88)]);
    let defs: Vec<(String, MelodyBody)> = vec![
        melody("notify-1", "Click plus two blips", 120, nkit.clone(), vec![ev(0, 0.0, 0.08), ev(1, 0.08, 0.3), ev(2, 0.5, 0.6)]),
        melody("notify-2", "Click plus two bells", 120, nkit, vec![ev(0, 0.0, 0.08), ev(4, 0.08, 0.4), ev(5, 0.6, 0.8)]),
        melody("nes-coin", "Mario-style coin", 140, kit(Square, 83, SCALE), vec![ev(0, 0.0, 0.15), ev(3, 0.15, 0.6)]),
        melody("nes-win", "Ascending arp with bass", 140, mix([(Square, 72), (Square, 74), (Square, 76), (Square, 79), (Square, 81), (Square, 84), (Triangle, 36), (Triangle, 38), (Triangle, 40), (Triangle, 43), (Triangle, 45), (Triangle, 48)]), vec![ev(0, 0.0, 0.15), ev(2, 0.15, 0.15), ev(3, 0.3, 0.15), ev(5, 0.45, 0.8), ev(6, 0.0, 0.45), ev(9, 0.45, 0.8)]),
        melody("nes-lose", "Descending two-note", 140, kit(Square, 74, SCALE), vec![ev(2, 0.0, 0.3), ev(0, 0.3, 0.8)]),
        melody("arc-coin", "Coin ka-ching", 140, mix([(Click, 84), (Bell, 96), (Square, 88), (Square, 84), (Zap, 88), (Zap, 84), (Kick, 40), (Kick, 36), (Static, 72), (Snare, 55), (Triangle, 36), (Glitch, 84)]), vec![ev(0, 0.0, 0.06), ev(1, 0.06, 0.5)]),
        melody("arc-alert", "Accelerating thumps", 120, kit(Kick, 36, SCALE), vec![ev(0, 0.0, 0.25), ev(0, 0.45, 0.25), ev(0, 0.8, 0.25), ev(0, 1.05, 0.5)]),
        melody("arc-win", "Zap plus coin plus arp", 140, mix([(Zap, 88), (Click, 84), (Bell, 96), (Square, 88), (Square, 91), (Square, 84), (Kick, 36), (Static, 72), (Snare, 55), (Triangle, 36), (Square, 79), (Bell, 91)]), vec![ev(0, 0.0, 0.3), ev(1, 0.35, 0.08), ev(2, 0.43, 0.3), ev(3, 0.75, 0.25), ev(4, 1.0, 0.5)]),
        melody("arc-boom", "Noise explosion", 120, mix([(Static, 72), (Static, 76), (Static, 79), (Static, 84), (Static, 67), (Static, 64), (Kick, 36), (Kick, 40), (Kick, 33), (Kick, 43), (Snare, 48), (Snare, 55)]), vec![ev(0, 0.0, 0.8), ev(6, 0.0, 0.8)]),
        melody("fm-ring", "Glassy ring bell", 120, kit(Bell, 89, SCALE), vec![ev(4, 0.0, 0.6)]),
        melody("fm-win", "Brass stabs with groove", 120, mix([(Brass, 64), (Brass, 67), (Brass, 72), (FmBass, 36), (FmBass, 36), (FmBass, 43), (Kick, 36), (Snare, 55), (Hat, 103), (Bell, 88), (FmBass, 40), (FmBass, 48)]), vec![ev(0, 0.0, 0.2), ev(1, 0.4, 0.2), ev(2, 0.8, 0.5), ev(3, 0.0, 0.2), ev(3, 0.5, 0.2), ev(5, 1.0, 0.5), ev(6, 0.0, 0.2), ev(7, 0.5, 0.2)]),
        melody("fm-lose", "Descending FM buzz", 120, kit(FmBass, 40, SCALE), vec![ev(4, 0.0, 0.3), ev(2, 0.3, 0.3), ev(0, 0.6, 0.8)]),
    ];
    assert_eq!(defs.len(), 12);
    defs.into_iter().collect()
}

fn sound(name: &str, inst: InstrumentId, note: u8, tweaks: Tweaks) -> (String, SoundFile) {
    let pad = Pad { instrument: inst, note, tweaks };
    assert!(check_pad_strict(name, &pad).is_empty(), "{name} invalid");
    (name.to_string(), SoundFile { format: FORMAT_SOUND.to_string(), version: FORMAT_VERSION, instrument: inst, note, tweaks })
}

fn sounds() -> BTreeMap<String, SoundFile> {
    use InstrumentId::*;
    let defs = vec![
        sound("blip", Blip, 96, Tweaks::default()),
        sound("bell", Bell, 88, Tweaks::default()),
        sound("click", Click, 84, Tweaks::default()),
        sound("kick", Kick, 36, Tweaks::default()),
        sound("hat", Hat, 108, Tweaks::default()),
        sound("chirp", Chirp, 91, Tweaks::default()),
        sound("static", Static, 72, Tweaks::default()),
        sound("glitch", Glitch, 84, Tweaks::default()),
        sound("square", Square, 84, Tweaks::default()),
        sound("triangle", Triangle, 36, Tweaks::default()),
        sound("snare", Snare, 48, Tweaks::default()),
        sound("zap", Zap, 88, Tweaks::default()),
        sound("fmbass", FmBass, 36, Tweaks::default()),
        sound("brass", Brass, 64, Tweaks::default()),
    ];
    assert_eq!(defs.len(), 14);
    defs.into_iter().collect()
}

fn preset(name: &str, pads: Vec<Pad>) -> (String, PresetFile) {
    let kit = Kit { grid: [3, 4], pads };
    assert!(check_kit_strict(name, &kit).is_empty(), "{name} invalid");
    (name.to_string(), PresetFile { format: FORMAT_PRESET.to_string(), version: FORMAT_VERSION, grid: kit.grid, pads: kit.pads })
}

fn pad(inst: InstrumentId, note: u8) -> Pad {
    Pad { instrument: inst, note, tweaks: Tweaks::default() }
}

fn padt(inst: InstrumentId, note: u8, pan: u8, reso: u8) -> Pad {
    Pad { instrument: inst, note, tweaks: Tweaks { pan, reso, ..Tweaks::default() } }
}

fn presets() -> BTreeMap<String, PresetFile> {
    use InstrumentId::*;
    let defs = vec![
        preset("nothing", vec![pad(Blip, 96), pad(Blip, 93), pad(Bell, 88), pad(Bell, 84), pad(Click, 84), pad(Kick, 36), pad(Kick, 43), pad(Hat, 108), pad(Hat, 103), pad(Chirp, 91), pad(Static, 72), pad(Glitch, 84)]),
        preset("nes", vec![pad(Square, 72), pad(Square, 76), pad(Square, 79), pad(Square, 84), pad(Square, 88), pad(Square, 91), pad(Triangle, 36), pad(Triangle, 40), pad(Triangle, 43), pad(Triangle, 48), pad(Snare, 48), pad(Snare, 55)]),
        preset("arcade", vec![pad(Zap, 88), pad(Zap, 84), pad(Kick, 40), pad(Kick, 36), pad(Click, 84), pad(Bell, 96), pad(Square, 88), pad(Square, 84), pad(Static, 72), pad(Snare, 55), pad(Triangle, 36), pad(Glitch, 84)]),
        preset("fm16", vec![pad(Bell, 96), pad(Bell, 91), pad(Brass, 64), pad(Brass, 67), pad(Brass, 72), pad(FmBass, 36), pad(FmBass, 40), pad(FmBass, 43), pad(Kick, 36), pad(Snare, 55), pad(Hat, 103), pad(Bell, 88)]),
        preset("nothing-new", vec![padt(Squelch, 84, 35, 0), padt(Squelch, 88, 65, 0), padt(Tick, 96, 35, 0), padt(Tick, 91, 65, 0), padt(Shimmer, 96, 35, 0), padt(Shimmer, 93, 65, 0), padt(Pulse, 84, 35, 40), padt(Pulse, 79, 65, 40), padt(Robot, 72, 35, 0), padt(Robot, 67, 65, 0), padt(Riser, 88, 35, 0), padt(Riser, 93, 65, 0)]),
        preset("retro-new", vec![padt(Lead, 72, 50, 25), padt(Lead, 76, 50, 25), padt(Lead, 79, 50, 25), pad(Growl, 36), pad(Growl, 43), pad(Crack, 48), pad(Crack, 55), pad(Dub, 48), pad(Dub, 55), pad(Zap, 88), pad(Square, 84), pad(Brass, 64)]),
    ];
    assert_eq!(defs.len(), 6);
    defs.into_iter().collect()
}

fn main() {
    let root = std::path::Path::new("assets/factory");
    for sub in ["melodies", "presets", "sounds"] {
        std::fs::create_dir_all(root.join(sub)).unwrap();
    }
    for (name, body) in melodies() {
        let file = MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body };
        std::fs::write(root.join("melodies").join(format!("{name}.json")), serde_json::to_string_pretty(&file).unwrap()).unwrap();
    }
    for (name, file) in presets() {
        std::fs::write(root.join("presets").join(format!("{name}.json")), serde_json::to_string_pretty(&file).unwrap()).unwrap();
    }
    for (name, file) in sounds() {
        std::fs::write(root.join("sounds").join(format!("{name}.json")), serde_json::to_string_pretty(&file).unwrap()).unwrap();
    }
    println!("factory library written to assets/factory (12 melodies, 6 presets, 14 sounds)");
}
