//! One-shot generator for the factory library (`assets/factory/`).
//! Run with `cargo run --example generate_factory`. Every entry is strictly
//! validated before writing, so a bad definition fails loudly here instead
//! of shipping a broken asset.

use not::model::*;
use std::collections::BTreeMap;

const SCALE: [i32; 12] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19];
const TRITONE: [i32; 12] = [0, 1, 6, 7, 11, 12, 13, 18, 19, 23, 24, 25];
const MINOR2: [i32; 12] = [0, 1, 2, 5, 7, 8, 12, 13, 14, 17, 19, 20];

fn kit(inst: InstrumentId, base: u8, scale: [i32; 12]) -> Kit {
    let pads = scale.into_iter().map(|off| Pad { instrument: inst, note: (base as i32 + off) as u8, tweaks: Tweaks::default() }).collect();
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
    let defs: Vec<(String, MelodyBody)> = vec![
        melody("info-1", "Neutral chime", 120, kit(InstrumentId::Glass, 72, SCALE), vec![ev(0, 0.0, 0.5), ev(2, 0.5, 1.5)]),
        melody("info-2", "Quick blip", 132, kit(InstrumentId::Chip, 72, SCALE), vec![ev(1, 0.0, 0.25), ev(3, 0.25, 1.0)]),
        melody("info-3", "Double tap", 120, kit(InstrumentId::Scanner, 72, SCALE), vec![ev(0, 0.0, 0.25), ev(0, 0.5, 0.25), ev(4, 1.0, 1.0)]),
        melody("warning-1", "Dissonant alarm", 140, kit(InstrumentId::Buzz, 47, TRITONE), vec![ev(0, 0.0, 0.5), ev(2, 0.5, 0.5), ev(0, 1.0, 0.5), ev(2, 1.5, 1.0)]),
        melody("warning-2", "Low grind", 132, kit(InstrumentId::Servo, 47, TRITONE), vec![ev(1, 0.0, 0.5), ev(3, 0.5, 1.0)]),
        melody("warning-3", "Sharp cluster", 150, kit(InstrumentId::Zap, 72, MINOR2), vec![ev(0, 0.0, 0.25), ev(1, 0.25, 0.25), ev(0, 0.5, 0.25), ev(1, 0.75, 1.0)]),
        melody("error-1", "Falling fault", 110, kit(InstrumentId::Buzz, 52, SCALE), vec![ev(4, 0.0, 0.5), ev(2, 0.5, 0.5), ev(0, 1.0, 1.5)]),
        melody("error-2", "Heavy drop", 100, kit(InstrumentId::Servo, 52, SCALE), vec![ev(5, 0.0, 0.75), ev(3, 0.75, 0.75), ev(1, 1.5, 1.5)]),
        melody("error-3", "Deep thud", 90, kit(InstrumentId::Thump, 36, SCALE), vec![ev(2, 0.0, 0.5), ev(1, 0.5, 0.5), ev(0, 1.0, 1.5)]),
        melody("connected-1", "Rising link", 130, kit(InstrumentId::Pluck, 60, SCALE), vec![ev(0, 0.0, 0.25), ev(2, 0.25, 0.25), ev(4, 0.5, 0.25), ev(5, 0.75, 1.0)]),
        melody("connected-2", "Glass join", 140, kit(InstrumentId::Glass, 72, SCALE), vec![ev(0, 0.0, 0.25), ev(2, 0.25, 0.25), ev(4, 0.5, 0.25), ev(5, 0.75, 1.0)]),
        melody("connected-3", "Chip handshake", 150, kit(InstrumentId::Chip, 72, SCALE), vec![ev(0, 0.0, 0.2), ev(2, 0.2, 0.2), ev(4, 0.4, 0.2), ev(7, 0.6, 1.0)]),
        melody("disconnected-1", "Falling link", 120, kit(InstrumentId::Pluck, 60, SCALE), vec![ev(5, 0.0, 0.25), ev(4, 0.25, 0.25), ev(2, 0.5, 0.25), ev(0, 0.75, 1.0)]),
        melody("disconnected-2", "Glass leave", 120, kit(InstrumentId::Glass, 72, SCALE), vec![ev(5, 0.0, 0.25), ev(4, 0.25, 0.25), ev(2, 0.5, 0.25), ev(0, 0.75, 1.0)]),
        melody("disconnected-3", "Power down", 100, kit(InstrumentId::Servo, 52, SCALE), vec![ev(4, 0.0, 0.5), ev(2, 0.5, 0.5), ev(0, 1.0, 1.5)]),
        melody("startup-1", "Boot sweep", 140, kit(InstrumentId::Scanner, 72, SCALE), vec![ev(0, 0.0, 0.2), ev(1, 0.2, 0.2), ev(2, 0.4, 0.2), ev(3, 0.6, 0.2), ev(4, 0.8, 1.0)]),
        melody("startup-2", "Chip awake", 150, kit(InstrumentId::Chip, 72, SCALE), vec![ev(0, 0.0, 0.2), ev(1, 0.2, 0.2), ev(2, 0.4, 0.2), ev(3, 0.6, 0.2), ev(4, 0.8, 0.4), ev(7, 1.2, 1.0)]),
        melody("startup-3", "Zap online", 130, kit(InstrumentId::Zap, 76, SCALE), vec![ev(0, 0.0, 0.25), ev(1, 0.25, 0.25), ev(2, 0.5, 0.25), ev(3, 0.75, 0.25), ev(4, 1.0, 1.0)]),
        melody("shutdown-1", "Power sweep", 120, kit(InstrumentId::Scanner, 72, SCALE), vec![ev(4, 0.0, 0.2), ev(3, 0.2, 0.2), ev(2, 0.4, 0.2), ev(1, 0.6, 0.2), ev(0, 0.8, 1.0)]),
        melody("shutdown-2", "Chip sleep", 110, kit(InstrumentId::Chip, 72, SCALE), vec![ev(4, 0.0, 0.2), ev(3, 0.2, 0.2), ev(2, 0.4, 0.2), ev(1, 0.6, 0.2), ev(0, 0.8, 1.0)]),
        melody("shutdown-3", "Deep off", 90, kit(InstrumentId::Thump, 36, SCALE), vec![ev(3, 0.0, 0.5), ev(2, 0.5, 0.5), ev(1, 1.0, 0.5), ev(0, 1.5, 1.0)]),
        melody("done-1", "Task resolved", 130, kit(InstrumentId::Pluck, 60, SCALE), vec![ev(0, 0.0, 0.25), ev(2, 0.25, 0.25), ev(4, 0.5, 0.75)]),
        melody("done-2", "Bright finish", 140, kit(InstrumentId::Glass, 72, SCALE), vec![ev(0, 0.0, 0.25), ev(4, 0.25, 0.5), ev(7, 0.75, 1.0)]),
        melody("done-3", "Retro win", 150, kit(InstrumentId::Chip, 72, SCALE), vec![ev(0, 0.0, 0.2), ev(2, 0.2, 0.2), ev(4, 0.4, 0.2), ev(7, 0.6, 1.0)]),
        melody("question-1", "Gentle ask", 120, kit(InstrumentId::Glass, 72, SCALE), vec![ev(2, 0.0, 0.5), ev(4, 0.5, 1.0)]),
        melody("question-2", "Curious blip", 130, kit(InstrumentId::Chip, 72, SCALE), vec![ev(1, 0.0, 0.4), ev(3, 0.4, 1.2)]),
        melody("question-3", "Hmm?", 120, kit(InstrumentId::Scanner, 72, SCALE), vec![ev(0, 0.0, 0.3), ev(0, 0.4, 0.3), ev(3, 0.8, 1.2)]),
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
    let defs = vec![
        sound("scanner-beep", InstrumentId::Scanner, 84, Tweaks::default()),
        sound("scanner-soft", InstrumentId::Scanner, 72, tw(90, 30, 70, 50, 30)),
        sound("scanner-harsh", InstrumentId::Scanner, 88, tw(100, 90, 40, 50, 80)),
        sound("glass-bell", InstrumentId::Glass, 84, Tweaks::default()),
        sound("glass-soft", InstrumentId::Glass, 72, tw(85, 35, 85, 50, 20)),
        sound("glass-shimmer", InstrumentId::Glass, 96, tw(90, 70, 70, 80, 30)),
        sound("pluck-string", InstrumentId::Pluck, 60, Tweaks::default()),
        sound("pluck-deep", InstrumentId::Pluck, 43, tw(95, 40, 75, 50, 25)),
        sound("servo-bot", InstrumentId::Servo, 55, Tweaks::default()),
        sound("servo-whir", InstrumentId::Servo, 64, tw(90, 55, 55, 70, 40)),
        sound("servo-clunk", InstrumentId::Servo, 43, tw(100, 45, 30, 50, 60)),
        sound("chip-blip", InstrumentId::Chip, 84, Tweaks::default()),
        sound("chip-coin", InstrumentId::Chip, 88, tw(95, 80, 60, 50, 35)),
        sound("chip-bass", InstrumentId::Chip, 48, tw(100, 50, 55, 50, 50)),
        sound("buzz-alarm", InstrumentId::Buzz, 55, Tweaks::default()),
        sound("buzz-soft", InstrumentId::Buzz, 48, tw(85, 30, 60, 50, 20)),
        sound("buzz-saw", InstrumentId::Buzz, 64, tw(100, 70, 50, 60, 75)),
        sound("zap-laser", InstrumentId::Zap, 88, Tweaks::default()),
        sound("zap-fall", InstrumentId::Zap, 76, tw(90, 60, 70, 50, 40)),
        sound("thump-kick", InstrumentId::Thump, 43, Tweaks::default()),
        sound("thump-deep", InstrumentId::Thump, 31, tw(100, 35, 80, 50, 30)),
        sound("thump-tock", InstrumentId::Thump, 55, tw(90, 70, 25, 50, 45)),
    ];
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

fn mood_kit(inst: InstrumentId, base: u8, offsets: [i32; 12]) -> Vec<Pad> {
    offsets.into_iter().map(|off| pad(inst, (base as i32 + off) as u8)).collect()
}

fn presets() -> BTreeMap<String, PresetFile> {
    let defs = vec![
        preset("starter", vec![pad(InstrumentId::Scanner, 84), pad(InstrumentId::Glass, 88), pad(InstrumentId::Chip, 84), pad(InstrumentId::Pluck, 72), pad(InstrumentId::Servo, 60), pad(InstrumentId::Buzz, 55), pad(InstrumentId::Zap, 88), pad(InstrumentId::Thump, 43), pad(InstrumentId::Glass, 79), pad(InstrumentId::Chip, 79), pad(InstrumentId::Pluck, 67), pad(InstrumentId::Scanner, 79)]),
        preset("cheerful", mood_kit(InstrumentId::Chip, 60, [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26])),
        preset("serious", mood_kit(InstrumentId::Pluck, 57, [0, 3, 5, 7, 10, 12, 15, 17, 19, 22, 24, 27])),
        preset("alarm", mood_kit(InstrumentId::Buzz, 45, [0, 1, 6, 7, 8, 12, 13, 18, 19, 20, 24, 25])),
        preset("mysterious", mood_kit(InstrumentId::Glass, 60, [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22])),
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
    println!("factory library written to assets/factory (27 melodies, 5 presets, 22 sounds)");
}
