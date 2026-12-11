//! One-shot generator for the factory library (`assets/factory/`).
//! Run with `cargo run --example generate_factory`. Every entry is strictly
//! validated before writing, so a bad definition fails loudly here instead
//! of shipping a broken asset.
//!
//! The library covers four families: warehouse scanners (`beep`, `scanner`),
//! R2D2-like droids (`droid`, `servo`), Amiga and early computers (`chip`,
//! `amiga`), and low-frequency buzzers (`buzz`, `thump`).

use not::model::*;
use std::collections::BTreeMap;

const SCALE: [i32; 12] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19];
const TRITONE: [i32; 12] = [0, 1, 6, 7, 11, 12, 13, 18, 19, 23, 24, 25];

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
    let defs: Vec<(String, MelodyBody)> = vec![
        melody("info-1", "Paging beep", 120, kit(Beep, 84, SCALE), vec![ev(0, 0.0, 0.4), ev(2, 0.4, 1.2)]),
        melody("info-2", "Till blip", 132, kit(Scanner, 88, SCALE), vec![ev(0, 0.0, 0.25), ev(0, 0.4, 0.9)]),
        melody("info-3", "Chip note", 120, kit(Chip, 76, SCALE), vec![ev(1, 0.0, 0.3), ev(3, 0.3, 1.0)]),
        melody("question-1", "Rising ask", 120, kit(Droid, 76, SCALE), vec![ev(0, 0.0, 0.5), ev(4, 0.5, 1.0)]),
        melody("question-2", "Curious pair", 130, mix([(Scanner, 88), (Scanner, 90), (Scanner, 92), (Scanner, 93), (Scanner, 95), (Scanner, 97), (Droid, 84), (Droid, 86), (Droid, 88), (Droid, 89), (Droid, 91), (Droid, 93)]), vec![ev(0, 0.0, 0.4), ev(6, 0.4, 1.2)]),
        melody("question-3", "Hmm?", 120, kit(Servo, 60, SCALE), vec![ev(2, 0.0, 0.4), ev(2, 0.5, 0.4), ev(5, 0.9, 1.1)]),
        melody("done-1", "Scan confirmed", 140, kit(Scanner, 84, SCALE), vec![ev(0, 0.0, 0.2), ev(2, 0.2, 0.2), ev(4, 0.4, 0.8)]),
        melody("done-2", "Task resolved", 130, kit(Amiga, 72, SCALE), vec![ev(0, 0.0, 0.25), ev(4, 0.25, 0.5), ev(7, 0.75, 1.0)]),
        melody("done-3", "Retro win", 150, kit(Chip, 72, SCALE), vec![ev(0, 0.0, 0.2), ev(2, 0.2, 0.2), ev(4, 0.4, 0.2), ev(7, 0.6, 1.0)]),
        melody("warning-1", "Till alarm", 140, mix([(Scanner, 91), (Scanner, 93), (Scanner, 95), (Scanner, 96), (Scanner, 98), (Scanner, 100), (Buzz, 50), (Buzz, 52), (Buzz, 53), (Buzz, 55), (Buzz, 57), (Buzz, 59)]), vec![ev(0, 0.0, 0.3), ev(6, 0.3, 0.3), ev(0, 0.6, 0.3), ev(6, 0.9, 1.0)]),
        melody("warning-2", "Low grind", 132, kit(Buzz, 39, TRITONE), vec![ev(1, 0.0, 0.5), ev(3, 0.5, 1.0)]),
        melody("warning-3", "Droid alert", 150, kit(Droid, 84, SCALE), vec![ev(0, 0.0, 0.25), ev(0, 0.3, 0.25), ev(2, 0.6, 1.0)]),
        melody("error-1", "Fault buzz", 110, kit(Buzz, 45, SCALE), vec![ev(4, 0.0, 0.5), ev(2, 0.5, 0.5), ev(0, 1.0, 1.5)]),
        melody("error-2", "Servo fail", 100, kit(Servo, 52, SCALE), vec![ev(5, 0.0, 0.75), ev(3, 0.75, 0.75), ev(1, 1.5, 1.5)]),
        melody("error-3", "Dead thud", 90, mix([(Thump, 36), (Thump, 38), (Thump, 40), (Thump, 41), (Thump, 43), (Thump, 45), (Buzz, 45), (Buzz, 47), (Buzz, 48), (Buzz, 50), (Buzz, 52), (Buzz, 53)]), vec![ev(0, 0.0, 0.5), ev(6, 0.5, 0.5), ev(0, 1.0, 1.5)]),
        melody("connected-1", "Modem handshake", 130, kit(Amiga, 64, SCALE), vec![ev(0, 0.0, 0.25), ev(2, 0.25, 0.25), ev(4, 0.5, 0.25), ev(5, 0.75, 1.0)]),
        melody("connected-2", "Droid hello", 140, kit(Droid, 76, SCALE), vec![ev(0, 0.0, 0.25), ev(2, 0.25, 0.25), ev(4, 0.5, 0.25), ev(5, 0.75, 1.0)]),
        melody("connected-3", "Chip link", 150, kit(Chip, 72, SCALE), vec![ev(0, 0.0, 0.2), ev(2, 0.2, 0.2), ev(4, 0.4, 0.2), ev(7, 0.6, 1.0)]),
        melody("disconnected-1", "Link lost", 120, kit(Amiga, 64, SCALE), vec![ev(5, 0.0, 0.25), ev(4, 0.25, 0.25), ev(2, 0.5, 0.25), ev(0, 0.75, 1.0)]),
        melody("disconnected-2", "Droid bye", 120, kit(Droid, 76, SCALE), vec![ev(5, 0.0, 0.25), ev(4, 0.25, 0.25), ev(2, 0.5, 0.25), ev(0, 0.75, 1.0)]),
        melody("disconnected-3", "Power down", 100, kit(Servo, 52, SCALE), vec![ev(4, 0.0, 0.5), ev(2, 0.5, 0.5), ev(0, 1.0, 1.5)]),
        melody("startup-1", "Boot beeps", 140, kit(Beep, 84, SCALE), vec![ev(0, 0.0, 0.2), ev(1, 0.2, 0.2), ev(2, 0.4, 0.2), ev(3, 0.6, 0.2), ev(4, 0.8, 1.0)]),
        melody("startup-2", "Amiga boot", 140, kit(Amiga, 60, SCALE), vec![ev(0, 0.0, 0.2), ev(1, 0.2, 0.2), ev(2, 0.4, 0.2), ev(3, 0.6, 0.2), ev(4, 0.8, 0.4), ev(7, 1.2, 1.0)]),
        melody("startup-3", "Droid online", 130, kit(Droid, 72, SCALE), vec![ev(0, 0.0, 0.25), ev(1, 0.25, 0.25), ev(2, 0.5, 0.25), ev(3, 0.75, 0.25), ev(4, 1.0, 1.0)]),
        melody("shutdown-1", "Logoff beeps", 120, kit(Beep, 84, SCALE), vec![ev(4, 0.0, 0.2), ev(3, 0.2, 0.2), ev(2, 0.4, 0.2), ev(1, 0.6, 0.2), ev(0, 0.8, 1.0)]),
        melody("shutdown-2", "Amiga off", 110, kit(Amiga, 60, SCALE), vec![ev(4, 0.0, 0.2), ev(3, 0.2, 0.2), ev(2, 0.4, 0.2), ev(1, 0.6, 0.2), ev(0, 0.8, 1.0)]),
        melody("shutdown-3", "Deep off", 90, kit(Thump, 36, SCALE), vec![ev(3, 0.0, 0.5), ev(2, 0.5, 0.5), ev(1, 1.0, 0.5), ev(0, 1.5, 1.0)]),
    ];
    assert_eq!(defs.len(), 27);
    defs.into_iter().collect()
}

fn sound(name: &str, inst: InstrumentId, note: u8, tweaks: Tweaks) -> (String, SoundFile) {
    let pad = Pad { instrument: inst, note, tweaks };
    assert!(check_pad_strict(name, &pad).is_empty(), "{name} invalid");
    (name.to_string(), SoundFile { format: FORMAT_SOUND.to_string(), version: FORMAT_VERSION, instrument: inst, note, tweaks })
}

fn tw(level: u8, brightness: u8, decay: u8, detune: u8, grit: u8) -> Tweaks {
    Tweaks { level, brightness, decay, detune, grit }
}

fn sounds() -> BTreeMap<String, SoundFile> {
    use InstrumentId::*;
    let defs = vec![
        sound("till-beep", Beep, 96, Tweaks::default()),
        sound("till-soft", Beep, 84, tw(85, 40, 70, 50, 20)),
        sound("scan-confirm", Scanner, 91, Tweaks::default()),
        sound("scan-bright", Scanner, 96, tw(95, 85, 45, 50, 45)),
        sound("scan-low", Scanner, 72, tw(100, 45, 60, 50, 35)),
        sound("droid-up", Droid, 84, Tweaks::default()),
        sound("droid-chirp", Droid, 91, tw(95, 70, 35, 50, 30)),
        sound("droid-mutter", Droid, 72, tw(90, 45, 70, 50, 40)),
        sound("servo-whir", Servo, 64, tw(90, 55, 55, 70, 40)),
        sound("servo-clunk", Servo, 43, tw(100, 45, 30, 50, 60)),
        sound("chip-blip", Chip, 84, Tweaks::default()),
        sound("chip-lead", Chip, 76, tw(95, 65, 60, 60, 40)),
        sound("chip-bass", Chip, 48, tw(100, 50, 55, 50, 50)),
        sound("amiga-stab", Amiga, 64, Tweaks::default()),
        sound("amiga-bass", Amiga, 43, tw(100, 45, 70, 50, 55)),
        sound("buzz-low", Buzz, 40, Tweaks::default()),
        sound("buzz-bell", Buzz, 47, tw(100, 40, 80, 50, 30)),
        sound("buzz-angry", Buzz, 52, tw(100, 60, 60, 60, 85)),
        sound("thump-knock", Thump, 43, Tweaks::default()),
        sound("thump-deep", Thump, 31, tw(100, 35, 80, 50, 30)),
    ];
    assert_eq!(defs.len(), 20);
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

fn presets() -> BTreeMap<String, PresetFile> {
    use InstrumentId::*;
    let defs = vec![
        preset("starter", vec![pad(Beep, 96), pad(Scanner, 91), pad(Droid, 84), pad(Servo, 55), pad(Chip, 84), pad(Amiga, 64), pad(Buzz, 45), pad(Thump, 43), pad(Beep, 88), pad(Droid, 91), pad(Chip, 88), pad(Amiga, 55)]),
        preset("warehouse", vec![pad(Beep, 84), pad(Scanner, 84), pad(Beep, 88), pad(Scanner, 88), pad(Beep, 91), pad(Scanner, 91), pad(Beep, 93), pad(Scanner, 93), pad(Beep, 96), pad(Scanner, 96), pad(Beep, 100), pad(Scanner, 100)]),
        preset("droids", vec![pad(Droid, 72), pad(Droid, 76), pad(Droid, 79), pad(Droid, 84), pad(Droid, 88), pad(Droid, 91), pad(Servo, 43), pad(Servo, 48), pad(Servo, 52), pad(Servo, 55), pad(Servo, 60), pad(Servo, 64)]),
        preset("amiga", vec![pad(Chip, 60), pad(Chip, 64), pad(Chip, 67), pad(Chip, 72), pad(Chip, 76), pad(Chip, 79), pad(Amiga, 43), pad(Amiga, 48), pad(Amiga, 52), pad(Amiga, 55), pad(Amiga, 60), pad(Amiga, 64)]),
        preset("buzzers", vec![pad(Buzz, 36), pad(Buzz, 38), pad(Buzz, 40), pad(Buzz, 43), pad(Buzz, 45), pad(Buzz, 47), pad(Thump, 31), pad(Thump, 34), pad(Thump, 36), pad(Thump, 38), pad(Thump, 41), pad(Thump, 43)]),
    ];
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
    println!("factory library written to assets/factory (27 melodies, 5 presets, 20 sounds)");
}
