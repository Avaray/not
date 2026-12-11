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
    let mut all_melodies = melodies();
    let review = review_melodies();
    println!("review set: {} melodies", review.len());
    all_melodies.extend(review);
    for (name, body) in &all_melodies {
        let file = MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body: body.clone() };
        std::fs::write(root.join("melodies").join(format!("{name}.json")), serde_json::to_string_pretty(&file).unwrap()).unwrap();
    }
    for (name, file) in presets() {
        std::fs::write(root.join("presets").join(format!("{name}.json")), serde_json::to_string_pretty(&file).unwrap()).unwrap();
    }
    for (name, file) in sounds() {
        std::fs::write(root.join("sounds").join(format!("{name}.json")), serde_json::to_string_pretty(&file).unwrap()).unwrap();
    }
    println!("factory library written to assets/factory ({} melodies, 6 presets, 14 sounds)", all_melodies.len());
}

// ---------- review set (dzwieki.md): every reference in 3 instrument variants ----------

enum P {
    M(u8),
    H(f32),
}

fn m(n: u8, s: f32, l: f32) -> (P, f32, f32) {
    (P::M(n), s, l)
}

fn h(f: f32, s: f32, l: f32) -> (P, f32, f32) {
    (P::H(f), s, l)
}

struct VV {
    notes: Vec<(P, f32, f32)>,
    inst: [InstrumentId; 3],
    shift: [i32; 3],
}

struct Spec {
    cat: &'static str,
    slug: &'static str,
    desc: &'static str,
    tempo: u32,
    voices: Vec<VV>,
}

fn hz_to_midi(f: f32) -> u8 {
    (69.0 + 12.0 * (f / 440.0).log2()).round().clamp(0.0, 127.0) as u8
}

fn variant_tweaks(vi: usize, pad_idx: usize) -> (u8, u8) {
    match vi {
        0 => (50, 0),
        1 => (50, 30),
        _ => (if pad_idx.is_multiple_of(2) { 35 } else { 65 }, 0),
    }
}

fn review_melodies() -> BTreeMap<String, MelodyBody> {
    use InstrumentId::*;
    let specs: Vec<Spec> = vec![
        // ---- 1. startup ----
        Spec { cat: "startup", slug: "gameboy", desc: "Game Boy ba-ding", tempo: 140, voices: vec![VV { notes: vec![m(84, 0.0, 0.2), m(96, 0.25, 0.8)], inst: [Square, Blip, Shimmer], shift: [0, 0, -12] }] },
        Spec { cat: "startup", slug: "pacstart", desc: "Pac-Man intro frag", tempo: 140, voices: vec![VV { notes: vec![m(71, 0.0, 0.18), m(83, 0.2, 0.18), m(78, 0.4, 0.18), m(75, 0.6, 0.18), m(83, 0.8, 0.18), m(78, 1.0, 0.18), m(75, 1.2, 0.18), m(83, 1.4, 0.6)], inst: [Square, Pulse, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "tetris", desc: "Tetris Korobeiniki frag", tempo: 140, voices: vec![VV { notes: vec![m(76, 0.0, 0.22), m(71, 0.25, 0.22), m(72, 0.5, 0.22), m(74, 0.75, 0.22), m(72, 1.0, 0.22), m(71, 1.25, 0.22), m(69, 1.5, 0.22), m(69, 1.75, 0.22), m(72, 2.0, 0.22), m(76, 2.25, 0.22), m(74, 2.5, 0.22), m(72, 2.75, 0.22), m(71, 3.0, 0.4)], inst: [Square, Shimmer, Pulse], shift: [0, 12, -12] }] },
        Spec { cat: "startup", slug: "sega", desc: "SEGA shout (pitched approx)", tempo: 130, voices: vec![VV { notes: vec![m(67, 0.0, 0.2), m(72, 0.25, 0.8)], inst: [Brass, Growl, Robot], shift: [0, -12, 12] }] },
        Spec { cat: "startup", slug: "mmtelein", desc: "Mega Man teleport in", tempo: 140, voices: vec![VV { notes: vec![m(72, 0.0, 0.6)], inst: [Riser, Chirp, Glitch], shift: [0, 12, -12] }] },
        Spec { cat: "startup", slug: "ffprelude", desc: "FF Prelude arp", tempo: 140, voices: vec![VV { notes: vec![m(60, 0.0, 0.12), m(64, 0.125, 0.12), m(67, 0.25, 0.12), m(72, 0.375, 0.12), m(76, 0.5, 0.12), m(79, 0.625, 0.12), m(84, 0.75, 0.12), m(79, 0.875, 0.12), m(76, 1.0, 0.12), m(72, 1.125, 0.12), m(67, 1.25, 0.12), m(64, 1.375, 0.2)], inst: [Shimmer, Bell, Pulse], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "spectrum", desc: "ZX Spectrum loading", tempo: 140, voices: vec![VV { notes: vec![h(807.0, 0.0, 0.9), h(1023.0, 1.0, 0.15), h(2045.0, 1.2, 0.15), h(1023.0, 1.4, 0.15), h(2045.0, 1.6, 0.3)], inst: [Square, Pulse, Static], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "tada", desc: "Tada-ish fanfare", tempo: 140, voices: vec![VV { notes: vec![m(74, 0.0, 0.2), m(79, 0.25, 0.7)], inst: [Brass, Lead, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "win95", desc: "Win95-ish rise", tempo: 140, voices: vec![VV { notes: vec![m(73, 0.0, 0.5), m(75, 0.4, 0.5), m(77, 0.8, 0.5), m(80, 1.2, 0.5)], inst: [Shimmer, Bell, Pulse], shift: [0, 12, -12] }] },
        Spec { cat: "startup", slug: "macchime", desc: "Mac chime chord", tempo: 120, voices: vec![VV { notes: vec![m(66, 0.0, 1.2), m(70, 0.0, 1.2), m(73, 0.0, 1.2)], inst: [Bell, Shimmer, Brass], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "postbeep", desc: "POST beep", tempo: 140, voices: vec![VV { notes: vec![h(900.0, 0.0, 0.35)], inst: [Blip, Tick, Square], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "applebeep", desc: "Apple II beep", tempo: 140, voices: vec![VV { notes: vec![h(1000.0, 0.0, 0.25)], inst: [Tick, Blip, Click], shift: [0, 0, 0] }] },
        Spec { cat: "startup", slug: "ps1", desc: "PS1-ish rising chord", tempo: 120, voices: vec![VV { notes: vec![m(60, 0.0, 1.5), m(67, 0.3, 1.5), m(72, 0.6, 1.5), m(76, 0.9, 1.5)], inst: [Shimmer, Bell, Pulse], shift: [0, 0, 12] }] },
        Spec { cat: "startup", slug: "tardis", desc: "TARDIS-ish wiorp", tempo: 120, voices: vec![VV { notes: vec![m(45, 0.0, 0.4), m(43, 0.5, 0.4), m(45, 1.0, 0.4), m(43, 1.5, 0.6)], inst: [Growl, Robot, Dub], shift: [0, 12, 12] }] },
        Spec { cat: "startup", slug: "thud", desc: "Terminator HUD ticks", tempo: 140, voices: vec![VV { notes: vec![h(2000.0, 0.0, 0.1), h(1500.0, 0.25, 0.1), h(2500.0, 0.5, 0.1), h(1800.0, 0.7, 0.2)], inst: [Tick, Square, Glitch], shift: [0, 0, 0] }] },
        // ---- 2. shutdown ----
        Spec { cat: "shutdown", slug: "win98", desc: "Win98-ish closing", tempo: 120, voices: vec![VV { notes: vec![m(79, 0.0, 0.3), m(76, 0.4, 0.3), m(72, 0.8, 0.9)], inst: [Bell, Shimmer, Pulse], shift: [0, 0, -12] }] },
        Spec { cat: "shutdown", slug: "mmteleout", desc: "Mega Man teleport out", tempo: 140, voices: vec![VV { notes: vec![m(72, 0.0, 0.6)], inst: [Zap, Kick, Glitch], shift: [0, -24, 0] }] },
        Spec { cat: "shutdown", slug: "hal", desc: "HAL-ish slowdown", tempo: 110, voices: vec![VV { notes: vec![m(72, 0.0, 0.8), m(67, 0.9, 0.8), m(60, 1.8, 1.2)], inst: [Dub, Bell, Robot], shift: [0, 0, 0] }] },
        Spec { cat: "shutdown", slug: "mariodown", desc: "Mario power-down run", tempo: 140, voices: vec![VV { notes: vec![m(76, 0.0, 0.1), m(74, 0.12, 0.1), m(72, 0.24, 0.1), m(71, 0.36, 0.1), m(69, 0.48, 0.1), m(67, 0.6, 0.1), m(65, 0.72, 0.1), m(64, 0.84, 0.2)], inst: [Square, Pulse, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "shutdown", slug: "marioover", desc: "Mario game over frag", tempo: 120, voices: vec![VV { notes: vec![m(72, 0.0, 0.4), m(67, 0.5, 0.4), m(64, 1.0, 1.2)], inst: [Triangle, Square, Pulse], shift: [0, 0, -12] }] },
        Spec { cat: "shutdown", slug: "tetrisover", desc: "Tetris game over", tempo: 120, voices: vec![VV { notes: vec![m(69, 0.0, 0.3), m(67, 0.4, 0.3), m(64, 0.8, 0.8)], inst: [Triangle, Dub, Bell], shift: [0, 0, 12] }] },
        Spec { cat: "shutdown", slug: "sonicover", desc: "Sonic game over", tempo: 120, voices: vec![VV { notes: vec![m(71, 0.0, 0.3), m(69, 0.4, 0.3), m(66, 0.8, 0.8)], inst: [Square, FmBass, Pulse], shift: [0, -24, 0] }] },
        Spec { cat: "shutdown", slug: "zeldaover", desc: "Zelda game over", tempo: 110, voices: vec![VV { notes: vec![m(67, 0.0, 0.4), m(64, 0.5, 0.4), m(60, 1.0, 1.0)], inst: [Triangle, Bell, Dub], shift: [0, 12, 0] }] },
        Spec { cat: "shutdown", slug: "doomdos", desc: "Doom oof-ish", tempo: 120, voices: vec![VV { notes: vec![m(50, 0.0, 0.3), m(45, 0.2, 0.5)], inst: [Growl, Kick, FmBass], shift: [0, 0, 0] }] },
        Spec { cat: "shutdown", slug: "pokeoff", desc: "Pokemon PC off", tempo: 140, voices: vec![VV { notes: vec![m(88, 0.0, 0.15), m(84, 0.25, 0.15), m(79, 0.5, 0.4)], inst: [Blip, Square, Tick], shift: [0, 0, 0] }] },
        Spec { cat: "shutdown", slug: "r2sleep", desc: "R2-D2 falling asleep", tempo: 130, voices: vec![VV { notes: vec![m(91, 0.0, 0.3), m(88, 0.35, 0.25), m(84, 0.65, 0.25), m(79, 0.95, 0.5)], inst: [Blip, Shimmer, Bell], shift: [0, -12, -12] }] },
        // ---- 3. info ----
        Spec { cat: "info", slug: "pong", desc: "Pong blips", tempo: 140, voices: vec![VV { notes: vec![h(459.0, 0.0, 0.15), h(226.0, 0.3, 0.15), h(490.0, 0.6, 0.3)], inst: [Square, Blip, Pulse], shift: [0, 12, 0] }] },
        Spec { cat: "info", slug: "coin", desc: "Mario coin", tempo: 140, voices: vec![VV { notes: vec![m(83, 0.0, 0.15), m(88, 0.2, 0.6)], inst: [Square, Bell, Shimmer], shift: [0, 12, -12] }] },
        Spec { cat: "info", slug: "oneup", desc: "Mario 1-UP arp", tempo: 150, voices: vec![VV { notes: vec![m(76, 0.0, 0.15), m(79, 0.18, 0.15), m(88, 0.36, 0.15), m(84, 0.54, 0.15), m(86, 0.72, 0.15), m(91, 0.9, 0.35)], inst: [Square, Lead, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "rupee", desc: "Zelda rupee-ish", tempo: 150, voices: vec![VV { notes: vec![m(91, 0.0, 0.12), m(95, 0.18, 0.4)], inst: [Bell, Shimmer, Glitch], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "sonring", desc: "Sonic ring-ish stereo", tempo: 150, voices: vec![VV { notes: vec![m(96, 0.0, 0.12), m(93, 0.15, 0.3)], inst: [Bell, Shimmer, Tick], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "waka", desc: "Pac-Man waka-waka", tempo: 150, voices: vec![VV { notes: vec![h(400.0, 0.0, 0.12), h(600.0, 0.15, 0.12), h(400.0, 0.3, 0.12), h(600.0, 0.45, 0.12)], inst: [Square, Pulse, Blip], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "doomding", desc: "Doom pickup ding", tempo: 140, voices: vec![VV { notes: vec![h(1319.0, 0.0, 0.4)], inst: [Bell, Shimmer, Triangle], shift: [0, 0, -24] }] },
        Spec { cat: "info", slug: "dtmf5", desc: "DTMF key 5", tempo: 140, voices: vec![VV { notes: vec![h(770.0, 0.0, 0.4), h(1336.0, 0.0, 0.4)], inst: [Blip, Bell, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "faxcng", desc: "Fax CNG beep", tempo: 140, voices: vec![VV { notes: vec![h(1100.0, 0.0, 1.1)], inst: [Blip, Tick, Square], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "redbox", desc: "Red box bursts", tempo: 150, voices: vec![VV { notes: vec![h(1700.0, 0.0, 0.15), h(2200.0, 0.0, 0.15), h(1700.0, 0.25, 0.15), h(2200.0, 0.25, 0.15), h(1700.0, 0.5, 0.15), h(2200.0, 0.5, 0.15)], inst: [Blip, Tick, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "simon", desc: "Simon 4 tones", tempo: 120, voices: vec![VV { notes: vec![h(415.0, 0.0, 0.3), h(310.0, 0.4, 0.3), h(252.0, 0.8, 0.3), h(209.0, 1.2, 0.5)], inst: [Square, Blip, Triangle], shift: [0, 12, 0] }] },
        Spec { cat: "info", slug: "trekok", desc: "Trek computer ok", tempo: 140, voices: vec![VV { notes: vec![m(88, 0.0, 0.15), m(93, 0.25, 0.45)], inst: [Blip, Shimmer, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "info", slug: "kitt", desc: "KITT scanner wuu", tempo: 120, voices: vec![VV { notes: vec![m(67, 0.0, 0.3), m(72, 0.35, 0.3), m(67, 0.7, 0.3), m(72, 1.05, 0.4)], inst: [Blip, Pulse, Robot], shift: [0, 0, 0] }] },
        // ---- 4. connected ----
        Spec { cat: "connected", slug: "v90", desc: "V.90 handshake frag", tempo: 120, voices: vec![VV { notes: vec![h(697.0, 0.0, 0.2), h(1209.0, 0.0, 0.2), h(2100.0, 0.5, 0.5), h(1400.0, 0.8, 0.15), h(1800.0, 1.0, 0.15)], inst: [Blip, Square, Chirp], shift: [0, 0, 0] }, VV { notes: vec![m(72, 1.2, 0.5)], inst: [Static, Crack, Snare], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "bell103", desc: "Bell 103 chirping", tempo: 150, voices: vec![VV { notes: vec![h(1070.0, 0.0, 0.12), h(1270.0, 0.15, 0.12), h(1070.0, 0.3, 0.12), h(1270.0, 0.45, 0.3)], inst: [Chirp, Blip, Square], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "v21", desc: "V.21 FSK", tempo: 150, voices: vec![VV { notes: vec![h(980.0, 0.0, 0.12), h(1180.0, 0.15, 0.12), h(980.0, 0.3, 0.12), h(1180.0, 0.45, 0.3)], inst: [Blip, Chirp, Pulse], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "bell202", desc: "Bell 202 flips", tempo: 150, voices: vec![VV { notes: vec![h(1200.0, 0.0, 0.1), h(2200.0, 0.12, 0.1), h(1200.0, 0.24, 0.1), h(2200.0, 0.36, 0.1), h(1200.0, 0.48, 0.1), h(2200.0, 0.6, 0.1)], inst: [Square, Blip, Tick], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "minitel", desc: "Minitel answer+FSK", tempo: 140, voices: vec![VV { notes: vec![h(2100.0, 0.0, 0.4), h(1300.0, 0.5, 0.12), h(2100.0, 0.65, 0.12), h(1300.0, 0.8, 0.25)], inst: [Blip, Chirp, Square], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "faxced", desc: "Fax CED tone", tempo: 140, voices: vec![VV { notes: vec![h(2100.0, 0.0, 2.8)], inst: [Blip, Bell, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "pldial", desc: "PL dial tone", tempo: 140, voices: vec![VV { notes: vec![h(425.0, 0.0, 2.3)], inst: [Blip, Triangle, Square], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "plring", desc: "PL ring bursts", tempo: 140, voices: vec![VV { notes: vec![h(425.0, 0.0, 0.9), h(425.0, 1.6, 0.9)], inst: [Blip, Triangle, Square], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "usdial", desc: "US dial tone", tempo: 140, voices: vec![VV { notes: vec![h(350.0, 0.0, 2.3), h(440.0, 0.0, 2.3)], inst: [Blip, Triangle, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "usring", desc: "US ring burst", tempo: 140, voices: vec![VV { notes: vec![h(440.0, 0.0, 2.3), h(480.0, 0.0, 2.3)], inst: [Blip, Bell, Triangle], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "ukring", desc: "UK double ring", tempo: 140, voices: vec![VV { notes: vec![h(400.0, 0.0, 0.9), h(450.0, 0.0, 0.9), h(400.0, 1.4, 0.9), h(450.0, 1.4, 0.9)], inst: [Blip, Square, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "epona", desc: "Epona's Song", tempo: 120, voices: vec![VV { notes: vec![m(74, 0.0, 0.25), m(71, 0.3, 0.25), m(69, 0.6, 0.25), m(74, 0.9, 0.25), m(71, 1.2, 0.25), m(69, 1.5, 0.25)], inst: [Bell, Triangle, Shimmer], shift: [0, -12, 0] }] },
        Spec { cat: "connected", slug: "usbcon", desc: "USB connect ba-ding", tempo: 140, voices: vec![VV { notes: vec![m(79, 0.0, 0.15), m(86, 0.2, 0.5)], inst: [Blip, Bell, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "connected", slug: "trekopen", desc: "Trek channel open", tempo: 150, voices: vec![VV { notes: vec![m(84, 0.0, 0.12), m(91, 0.15, 0.35)], inst: [Chirp, Blip, Riser], shift: [0, 0, 0] }] },
        // ---- 5. disconnected ----
        Spec { cat: "disconnected", slug: "bluebox", desc: "2600 Hz line tone", tempo: 140, voices: vec![VV { notes: vec![h(2600.0, 0.0, 2.3)], inst: [Blip, Tick, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "plbusy", desc: "PL busy", tempo: 140, voices: vec![VV { notes: vec![h(425.0, 0.0, 1.17), h(425.0, 2.33, 1.17)], inst: [Blip, Square, Click], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "plover", desc: "PL overload", tempo: 140, voices: vec![VV { notes: vec![h(425.0, 0.0, 0.58), h(425.0, 1.17, 0.58), h(425.0, 2.33, 0.58)], inst: [Square, Blip, Tick], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "usbusy", desc: "US busy", tempo: 140, voices: vec![VV { notes: vec![h(480.0, 0.0, 1.17), h(620.0, 0.0, 1.17), h(480.0, 2.33, 1.17), h(620.0, 2.33, 1.17)], inst: [Blip, Square, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "usreord", desc: "US reorder", tempo: 140, voices: vec![VV { notes: vec![h(480.0, 0.0, 0.58), h(620.0, 0.0, 0.58), h(480.0, 1.17, 0.58), h(620.0, 1.17, 0.58), h(480.0, 2.33, 0.58), h(620.0, 2.33, 0.58)], inst: [Square, Blip, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "ukbusy", desc: "UK busy", tempo: 140, voices: vec![VV { notes: vec![h(400.0, 0.0, 0.875), h(400.0, 1.75, 0.875), h(400.0, 3.5, 0.875)], inst: [Blip, Triangle, Square], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "nocarrier", desc: "NO CARRIER vanish", tempo: 140, voices: vec![VV { notes: vec![h(2100.0, 0.0, 1.0)], inst: [Blip, Square, Bell], shift: [0, 0, 0] }, VV { notes: vec![h(2000.0, 1.0, 0.1)], inst: [Click, Tick, Glitch], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "usbdis", desc: "USB disconnect", tempo: 140, voices: vec![VV { notes: vec![m(86, 0.0, 0.15), m(79, 0.2, 0.5)], inst: [Blip, Bell, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "trekclose", desc: "Trek channel close", tempo: 150, voices: vec![VV { notes: vec![m(91, 0.0, 0.12), m(84, 0.15, 0.35)], inst: [Blip, Dub, Tick], shift: [0, -12, 0] }] },
        Spec { cat: "disconnected", slug: "r2sad", desc: "R2-D2 sadness", tempo: 120, voices: vec![VV { notes: vec![m(88, 0.0, 0.3), m(84, 0.35, 0.3), m(79, 0.7, 0.6)], inst: [Robot, Dub, Shimmer], shift: [0, -12, 0] }] },
        Spec { cat: "disconnected", slug: "sonrings", desc: "Sonic rings scatter", tempo: 150, voices: vec![VV { notes: vec![m(96, 0.0, 0.08), m(93, 0.1, 0.08), m(88, 0.2, 0.08), m(84, 0.3, 0.08), m(79, 0.4, 0.3)], inst: [Bell, Shimmer, Glitch], shift: [0, 0, 0] }] },
        Spec { cat: "disconnected", slug: "doomswitch", desc: "Doom switch klak", tempo: 150, voices: vec![VV { notes: vec![m(60, 0.0, 0.08), h(2000.0, 0.0, 0.06)], inst: [Click, Tick, Snare], shift: [0, 0, -12] }] },
        // ---- 6. warning ----
        Spec { cat: "warning", slug: "sinistar", desc: "Sinistar alert", tempo: 120, voices: vec![VV { notes: vec![m(58, 0.0, 0.15), m(62, 0.2, 0.15), m(53, 0.4, 0.6)], inst: [Robot, Squelch, Dub], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "invaders", desc: "Invaders march", tempo: 140, voices: vec![VV { notes: vec![m(45, 0.0, 0.15), m(45, 0.3, 0.15), m(45, 0.6, 0.15), m(44, 0.85, 0.2)], inst: [FmBass, Growl, Dub], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "contrabass", desc: "Contrabass march", tempo: 140, voices: vec![VV { notes: vec![m(40, 0.0, 0.2), m(40, 0.35, 0.2), m(40, 0.7, 0.2), m(39, 1.0, 0.3)], inst: [Triangle, FmBass, Dub], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "collectcall", desc: "Collect call phrase (pitched approx)", tempo: 120, voices: vec![VV { notes: vec![m(72, 0.0, 0.12), m(76, 0.15, 0.12), m(79, 0.3, 0.12), m(81, 0.45, 0.12), m(79, 0.6, 0.12), m(76, 0.75, 0.3)], inst: [Robot, Lead, Squelch], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "redalert", desc: "Red Alert siren-ish (pitched approx)", tempo: 120, voices: vec![VV { notes: vec![m(62, 0.0, 0.2), m(67, 0.25, 0.2), m(69, 0.5, 0.4)], inst: [Squelch, Robot, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "mariowarn", desc: "Mario hurry-up motif", tempo: 160, voices: vec![VV { notes: vec![m(83, 0.0, 0.1), m(81, 0.12, 0.1), m(79, 0.24, 0.1), m(81, 0.36, 0.1), m(83, 0.48, 0.3)], inst: [Square, Blip, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "zeldalow", desc: "Zelda low-HP beep", tempo: 160, voices: vec![VV { notes: vec![m(88, 0.0, 0.06), m(88, 0.25, 0.06), m(88, 0.5, 0.06), m(88, 0.75, 0.06), m(88, 1.0, 0.2)], inst: [Square, Tick, Blip], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "wicked", desc: "Sega shout-ish (pitched approx)", tempo: 140, voices: vec![VV { notes: vec![m(64, 0.0, 0.2), m(65, 0.25, 0.5)], inst: [Lead, Robot, Pulse], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "commlink", desc: "Navi-objection-ish (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(79, 0.0, 0.1), m(86, 0.12, 0.1), m(91, 0.24, 0.35)], inst: [Brass, Shimmer, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "fatality", desc: "MK announcer-ish (pitched approx)", tempo: 120, voices: vec![VV { notes: vec![m(65, 0.0, 0.15), m(61, 0.2, 0.15), m(57, 0.4, 0.15), m(53, 0.6, 0.5)], inst: [Robot, Brass, Squelch], shift: [0, 0, 0] }] },
        Spec { cat: "warning", slug: "doglaugh", desc: "Duck Hunt laugh (pitched approx)", tempo: 160, voices: vec![VV { notes: vec![m(77, 0.0, 0.08), m(74, 0.1, 0.08), m(77, 0.2, 0.08), m(74, 0.3, 0.08), m(70, 0.4, 0.25)], inst: [Glitch, Square, Brass], shift: [0, 0, -12] }] },
        Spec { cat: "warning", slug: "oof", desc: "Oof thud-ish (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(64, 0.0, 0.12), m(57, 0.1, 0.35)], inst: [Squelch, Robot, Dub], shift: [0, 0, -12] }] },
        Spec { cat: "warning", slug: "allahu", desc: "Fortnite honk-ish (pitched approx)", tempo: 140, voices: vec![VV { notes: vec![m(79, 0.0, 0.1), m(77, 0.15, 0.1), m(74, 0.3, 0.4)], inst: [Brass, Squelch, Square], shift: [0, 0, 0] }] },
        // ---- 7. error ----
        Spec { cat: "error", slug: "metalgear", desc: "Metal Gear alert", tempo: 165, voices: vec![VV { notes: vec![m(79, 0.0, 0.05), m(89, 0.07, 0.4)], inst: [Shimmer, Blip, Riser], shift: [0, 0, 0] }, VV { notes: vec![m(62, 0.07, 0.2)], inst: [Static, Crack, Snare], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "tada", desc: "Win95 TaDa chime", tempo: 130, voices: vec![VV { notes: vec![m(79, 0.0, 0.2), m(76, 0.2, 0.2), m(72, 0.4, 0.2), m(79, 0.6, 0.5)], inst: [Bell, Shimmer, Triangle], shift: [0, 0, -12] }] },
        Spec { cat: "error", slug: "bsod", desc: "Windows critical stop-ish (pitched approx)", tempo: 130, voices: vec![VV { notes: vec![m(77, 0.0, 0.12), m(69, 0.15, 0.4)], inst: [Bell, Shimmer, Brass], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "chord", desc: "Mac Sosumi-ish (pitched approx)", tempo: 140, voices: vec![VV { notes: vec![m(72, 0.0, 0.15), m(67, 0.0, 0.15), m(64, 0.0, 0.15), m(69, 0.2, 0.15), m(65, 0.2, 0.15), m(62, 0.2, 0.15)], inst: [Lead, Triangle, Pulse], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "sosumi", desc: "Sosumi xylophone-ish (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(84, 0.0, 0.1), m(79, 0.12, 0.1), m(76, 0.24, 0.25)], inst: [Bell, Shimmer, Tick], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "macsad", desc: "Sad Mac chord-ish (pitched approx)", tempo: 110, voices: vec![VV { notes: vec![m(65, 0.0, 0.6), m(61, 0.0, 0.6), m(56, 0.0, 0.6)], inst: [Squelch, Robot, Brass], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "amiga", desc: "Amiga Guru buzz", tempo: 130, voices: vec![VV { notes: vec![m(43, 0.0, 0.5), m(43, 0.55, 0.5)], inst: [Growl, FmBass, Snare], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "printerror", desc: "Printer panic rattle", tempo: 160, voices: vec![VV { notes: vec![m(50, 0.0, 0.05), m(55, 0.08, 0.05), m(48, 0.16, 0.05), m(55, 0.24, 0.05), m(50, 0.32, 0.2)], inst: [Static, Crack, Snare], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "seagate", desc: "Click of death", tempo: 150, voices: vec![VV { notes: vec![m(70, 0.0, 0.04), m(70, 0.25, 0.04), m(70, 0.5, 0.04), m(70, 0.75, 0.04)], inst: [Click, Tick, Crack], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "hardfail", desc: "HDD head crash", tempo: 140, voices: vec![VV { notes: vec![m(52, 0.0, 0.3), m(50, 0.4, 0.5)], inst: [Static, Crack, Snare], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "mariodie", desc: "Mario death descend", tempo: 100, voices: vec![VV { notes: vec![m(76, 0.0, 0.15), m(71, 0.2, 0.15), m(67, 0.4, 0.15), m(64, 0.6, 0.15), m(60, 0.8, 0.2), m(55, 1.0, 0.5)], inst: [Square, Squelch, Robot], shift: [0, 0, 0] }] },
        Spec { cat: "error", slug: "gameover", desc: "Zelda game over frag", tempo: 90, voices: vec![VV { notes: vec![m(72, 0.0, 0.3), m(67, 0.4, 0.3), m(64, 0.8, 0.9)], inst: [Triangle, Lead, Bell], shift: [0, 0, 0] }] },
        // ---- 8. question ----
        Spec { cat: "question", slug: "navi", desc: "Navi hey-listen-ish (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(84, 0.0, 0.1), m(88, 0.12, 0.1), m(91, 0.24, 0.35)], inst: [Shimmer, Chirp, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "heyover", desc: "Hey-over chirp (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(79, 0.0, 0.1), m(86, 0.12, 0.25)], inst: [Chirp, Shimmer, Blip], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "tetrisd", desc: "Tetris hold + drop", tempo: 150, voices: vec![VV { notes: vec![m(57, 0.0, 0.3), m(48, 0.35, 0.25)], inst: [Square, FmBass, Triangle], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "zeldasec", desc: "Zelda secret", tempo: 140, voices: vec![VV { notes: vec![m(67, 0.0, 0.12), m(70, 0.12, 0.12), m(74, 0.24, 0.12), m(79, 0.36, 0.4)], inst: [Square, Shimmer, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "ffvict", desc: "FF victory frag", tempo: 160, voices: vec![VV { notes: vec![m(72, 0.0, 0.12), m(72, 0.15, 0.12), m(72, 0.3, 0.12), m(76, 0.45, 0.4)], inst: [Brass, Lead, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "mkwarn", desc: "MK warning motif-ish (pitched approx)", tempo: 130, voices: vec![VV { notes: vec![m(60, 0.0, 0.15), m(63, 0.2, 0.15), m(67, 0.4, 0.4)], inst: [Robot, Brass, Squelch], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "getover", desc: "Scorpion taunt-ish (pitched approx)", tempo: 130, voices: vec![VV { notes: vec![m(67, 0.0, 0.12), m(65, 0.15, 0.12), m(62, 0.3, 0.35)], inst: [Squelch, Robot, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "pokecenter", desc: "PokeCenter heal", tempo: 140, voices: vec![VV { notes: vec![m(72, 0.0, 0.12), m(76, 0.15, 0.12), m(79, 0.3, 0.12), m(84, 0.45, 0.4)], inst: [Shimmer, Bell, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "pokebattle", desc: "Pokemon battle sting", tempo: 165, voices: vec![VV { notes: vec![m(69, 0.0, 0.1), m(72, 0.12, 0.1), m(76, 0.24, 0.3)], inst: [Square, Lead, Brass], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "simheal", desc: "Sims plumbob-ish (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(88, 0.0, 0.1), m(91, 0.12, 0.1), m(86, 0.24, 0.25)], inst: [Bell, Shimmer, Glitch], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "sims", desc: "Simlish blurb (pitched approx)", tempo: 160, voices: vec![VV { notes: vec![m(74, 0.0, 0.08), m(78, 0.1, 0.08), m(71, 0.2, 0.08), m(76, 0.3, 0.2)], inst: [Robot, Squelch, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "question", slug: "portal", desc: "Portal turret chirp-ish (pitched approx)", tempo: 150, voices: vec![VV { notes: vec![m(83, 0.0, 0.08), m(79, 0.1, 0.08), m(86, 0.2, 0.2)], inst: [Chirp, Robot, Shimmer], shift: [0, 0, 0] }] },
        // ---- 9. stage ----
        Spec { cat: "stage", slug: "sega", desc: "Sega choir-ish (pitched approx)", tempo: 110, voices: vec![VV { notes: vec![m(64, 0.0, 0.3), m(67, 0.35, 0.9)], inst: [Brass, Shimmer, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "mariocoin", desc: "Mario coin", tempo: 165, voices: vec![VV { notes: vec![m(83, 0.0, 0.08), m(88, 0.1, 0.5)], inst: [Square, Shimmer, Bell], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "mario1up", desc: "Mario 1-UP", tempo: 165, voices: vec![VV { notes: vec![m(76, 0.0, 0.1), m(79, 0.12, 0.1), m(83, 0.24, 0.1), m(88, 0.36, 0.1), m(91, 0.48, 0.1), m(95, 0.6, 0.4)], inst: [Square, Bell, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "zeldachest", desc: "Zelda chest fanfare", tempo: 150, voices: vec![VV { notes: vec![m(72, 0.0, 0.12), m(76, 0.15, 0.12), m(79, 0.3, 0.12), m(84, 0.45, 0.45)], inst: [Brass, Square, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "tetris", desc: "Tetris clear chirp", tempo: 150, voices: vec![VV { notes: vec![m(69, 0.0, 0.1), m(73, 0.12, 0.1), m(76, 0.24, 0.1), m(81, 0.36, 0.35)], inst: [Square, Chirp, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "tetrisb", desc: "Korobeiniki frag", tempo: 132, voices: vec![VV { notes: vec![m(76, 0.0, 0.25), m(71, 0.3, 0.15), m(72, 0.45, 0.15), m(74, 0.6, 0.25), m(72, 0.9, 0.15), m(71, 1.05, 0.15), m(69, 1.2, 0.4)], inst: [Square, Lead, Pulse], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "pacstart", desc: "Pac-Man intro frag", tempo: 150, voices: vec![VV { notes: vec![m(71, 0.0, 0.12), m(75, 0.12, 0.12), m(79, 0.24, 0.12), m(75, 0.36, 0.12), m(79, 0.48, 0.3)], inst: [Square, Pulse, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "pacdeath", desc: "Pac-Man death sweep", tempo: 120, voices: vec![VV { notes: vec![m(84, 0.0, 0.1), m(79, 0.12, 0.1), m(74, 0.24, 0.1), m(69, 0.36, 0.1), m(64, 0.48, 0.1), m(60, 0.6, 0.3)], inst: [Zap, Square, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "sonring", desc: "Sonic ring", tempo: 165, voices: vec![VV { notes: vec![m(88, 0.0, 0.2), m(93, 0.0, 0.5)], inst: [Bell, Shimmer, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "sonjump", desc: "Sonic jump blip", tempo: 165, voices: vec![VV { notes: vec![m(72, 0.0, 0.08), m(76, 0.1, 0.08), m(81, 0.2, 0.2)], inst: [Chirp, Blip, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "sonspin", desc: "Sonic spin whirr", tempo: 165, voices: vec![VV { notes: vec![m(76, 0.0, 0.06), m(79, 0.08, 0.06), m(83, 0.16, 0.06), m(86, 0.24, 0.25)], inst: [Chirp, Glitch, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "doomdoor", desc: "Doom door grind", tempo: 120, voices: vec![VV { notes: vec![m(43, 0.0, 0.6), m(45, 0.7, 0.5)], inst: [Growl, FmBass, Dub], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "doomtele", desc: "Doom teleport whoosh", tempo: 150, voices: vec![VV { notes: vec![m(72, 0.0, 0.08), m(76, 0.1, 0.08), m(81, 0.2, 0.08), m(86, 0.3, 0.3)], inst: [Riser, Chirp, Zap], shift: [0, 0, 0] }] },
        Spec { cat: "stage", slug: "m64paint", desc: "M64 painting swirl", tempo: 140, voices: vec![VV { notes: vec![m(72, 0.0, 0.15), m(76, 0.18, 0.15), m(81, 0.36, 0.15), m(86, 0.54, 0.4)], inst: [Shimmer, Bell, Riser], shift: [0, 0, 0] }] },
        // ---- 10. completed ----
        Spec { cat: "completed", slug: "mariowin", desc: "Mario stage clear frag", tempo: 160, voices: vec![VV { notes: vec![m(72, 0.0, 0.1), m(76, 0.12, 0.1), m(79, 0.24, 0.1), m(84, 0.36, 0.1), m(86, 0.48, 0.1), m(88, 0.6, 0.45)], inst: [Square, Brass, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "zeldafan", desc: "Zelda item fanfare frag", tempo: 150, voices: vec![VV { notes: vec![m(72, 0.0, 0.15), m(74, 0.18, 0.15), m(76, 0.36, 0.15), m(79, 0.54, 0.5)], inst: [Brass, Lead, Shimmer], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "ootspirit", desc: "OoT spirit chime", tempo: 140, voices: vec![VV { notes: vec![m(79, 0.0, 0.2), m(83, 0.25, 0.2), m(86, 0.5, 0.5)], inst: [Shimmer, Bell, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "ffwin", desc: "FF fanfare frag", tempo: 150, voices: vec![VV { notes: vec![m(72, 0.0, 0.2), m(72, 0.25, 0.2), m(72, 0.5, 0.2), m(76, 0.75, 0.5)], inst: [Brass, Square, Lead], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "sontally", desc: "Sonic tally cascade", tempo: 165, voices: vec![VV { notes: vec![m(72, 0.0, 0.08), m(76, 0.1, 0.08), m(79, 0.2, 0.08), m(84, 0.3, 0.08), m(88, 0.4, 0.3)], inst: [Bell, Shimmer, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "warcraft", desc: "Warcraft work-done-ish (pitched approx)", tempo: 130, voices: vec![VV { notes: vec![m(67, 0.0, 0.12), m(64, 0.15, 0.12), m(60, 0.3, 0.35)], inst: [Robot, Brass, Squelch], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "scvready", desc: "SCV ready-ish (pitched approx)", tempo: 140, voices: vec![VV { notes: vec![m(72, 0.0, 0.1), m(76, 0.12, 0.25)], inst: [Robot, Squelch, Chirp], shift: [0, 0, 0] }] },
        Spec { cat: "completed", slug: "qq", desc: "ICQ uh-oh", tempo: 140, voices: vec![VV { notes: vec![m(77, 0.0, 0.12), m(72, 0.15, 0.3)], inst: [Chirp, Bell, Shimmer], shift: [0, 0, 0] }] },
    ];
    build_review(specs)
}

fn build_review(specs: Vec<Spec>) -> BTreeMap<String, MelodyBody> {
    let mut out = BTreeMap::new();
    for spec in &specs {
        for (vi, suffix) in ['a', 'b', 'c'].iter().enumerate() {
            let name = format!("{}-{}-{suffix}", spec.cat, spec.slug);
            assert!(name.len() <= 32, "{name} too long");
            let mut pmap: BTreeMap<(usize, u8), usize> = BTreeMap::new();
            let mut pads: Vec<Pad> = Vec::new();
            for (voice_idx, voice) in spec.voices.iter().enumerate() {
                let inst = voice.inst[vi];
                let (lo, hi) = inst.note_range();
                for (p, _, _) in &voice.notes {
                    let base = match p {
                        P::M(n) => *n as i32,
                        P::H(f) => hz_to_midi(*f) as i32,
                    };
                    let midi = base + voice.shift[vi];
                    assert!((lo as i32..=hi as i32).contains(&midi), "{name}: {midi} out of {inst:?} range {lo}-{hi}");
                    let midi = midi as u8;
                    if let std::collections::btree_map::Entry::Vacant(e) = pmap.entry((voice_idx, midi)) {
                        let (pan, reso) = variant_tweaks(vi, pads.len());
                        e.insert(pads.len());
                        pads.push(Pad { instrument: inst, note: midi, tweaks: Tweaks { pan, reso, ..Tweaks::default() } });
                    }
                }
            }
            assert!(pads.len() <= 12, "{name}: too many pads");
            let lead = spec.voices[0].inst[vi];
            let (llo, lhi) = lead.note_range();
            let mut fill_note = pads[0].note as i32;
            while pads.len() < 12 {
                fill_note += 1;
                let nn = fill_note.clamp(llo as i32, lhi as i32) as u8;
                let (pan, reso) = variant_tweaks(vi, pads.len());
                pads.push(Pad { instrument: lead, note: nn, tweaks: Tweaks { pan, reso, ..Tweaks::default() } });
            }
            let kit = Kit { grid: [3, 4], pads };
            let mut events: Vec<Event> = Vec::new();
            for (voice_idx, voice) in spec.voices.iter().enumerate() {
                for (p, s, l) in &voice.notes {
                    let base = match p {
                        P::M(n) => *n as i32,
                        P::H(f) => hz_to_midi(*f) as i32,
                    };
                    let midi = (base + voice.shift[vi]) as u8;
                    let pad = pmap[&(voice_idx, midi)];
                    events.push(Event { start: (s * 96.0).round() as u32, len: (l * 96.0).round().max(1.0) as u32, pad });
                }
            }
            events.sort_by_key(|e| e.start);
            let body = MelodyBody { description: spec.desc.to_string(), tempo: spec.tempo, volume: 1.0, repeat: Repeat::default(), kit, events };
            let problems = check_melody_strict(&name, &body);
            assert!(problems.is_empty(), "{name}: {problems:?}");
            let end_sec = body.events.iter().map(|e| (e.start + e.len) as f32 * 60.0 / spec.tempo as f32 / 96.0).fold(0.0, f32::max);
            assert!((1.0..=3.0).contains(&(end_sec + 1.0)), "{name}: duration out of 1-3s");
            out.insert(name, body);
        }
    }
    out
}
