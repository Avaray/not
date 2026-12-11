//! One-shot generator for the factory library (`assets/factory/`).
//! Run with `cargo run --example generate_factory`. Every entry is strictly
//! validated before writing, so a bad definition fails loudly here instead
//! of shipping a broken asset.
//!
//! The library holds 31 reviewed melodies; 5 still generated here, the rest
//! are static files in assets/factory/melodies (specs removed after selection;
//! see git history).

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
    let defs: Vec<(String, MelodyBody)> = vec![
        melody("done-a", "Brass stabs with groove", 120, mix([(Brass, 64), (Brass, 67), (Brass, 72), (FmBass, 36), (FmBass, 36), (FmBass, 43), (Kick, 36), (Snare, 55), (Hat, 103), (Bell, 88), (FmBass, 40), (FmBass, 48)]), vec![ev(0, 0.0, 0.2), ev(1, 0.4, 0.2), ev(2, 0.8, 0.5), ev(3, 0.0, 0.2), ev(3, 0.5, 0.2), ev(5, 1.0, 0.5), ev(6, 0.0, 0.2), ev(7, 0.5, 0.2)]),
        melody("error-b", "Descending FM buzz", 120, kit(FmBass, 40, SCALE), vec![ev(4, 0.0, 0.3), ev(2, 0.3, 0.3), ev(0, 0.6, 0.8)]),
    ];
    assert_eq!(defs.len(), 2);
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
    let sets = sets_melodies();
    println!("candidate sets: {} melodies", sets.len());
    all_melodies.extend(sets);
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

// ---------- candidate sets: 3 x 6 agent-category melodies ----------
// The 54 selected backup melodies are static files in assets/factory/melodies
// (their review specs were removed after selection; see git history). The sets
// below are new compositions derived from the backup analysis:
//   question: rising 2-4 notes, high (75-90), tempo ~150, ends unresolved
//   error: descending 3-6 notes, mid->low (75-45), slower ~110-130, longer
//   warning: 2-note motif, mid (60-80), tempo ~140
//   step: ascending 3-5 notes, high (75-95), fast ~155-160
//   done: ascending 4-6 note arp/fanfare, mid-high (65-88), ~140-150
//   start: short HIGH descending chirp (95-80), ~145
// Set 1 is bright digital (dry center), set 2 chip+brass (wide stereo),
// set 3 soft textured (resonant filter).

enum P {
    M(u8),
}

fn m(n: u8, s: f32, l: f32) -> (P, f32, f32) {
    (P::M(n), s, l)
}

struct SVoice {
    notes: Vec<(P, f32, f32)>,
    inst: InstrumentId,
    shift: i32,
}

struct Single {
    name: &'static str,
    desc: &'static str,
    tempo: u32,
    style: u8,
    voices: Vec<SVoice>,
}

fn set_tweaks(style: u8, pad_idx: usize) -> (u8, u8) {
    match style {
        0 => (50, 0),
        1 => (if pad_idx.is_multiple_of(2) { 35 } else { 65 }, 0),
        _ => (50, 30),
    }
}

fn sv(inst: InstrumentId, shift: i32, notes: Vec<(P, f32, f32)>) -> SVoice {
    SVoice { notes, inst, shift }
}

fn sets_melodies() -> BTreeMap<String, MelodyBody> {
    use InstrumentId::*;
    let defs: Vec<Single> = vec![
        // ---- set 1: bright digital ----
        Single { name: "step-d", desc: "Bright blip climb", tempo: 160, style: 0, voices: vec![sv(Blip, 0, vec![m(81, 0.0, 0.08), m(84, 0.1, 0.08), m(88, 0.2, 0.08), m(91, 0.3, 0.25)])] },
        // ---- set 2: chip + brass ----
        Single { name: "question-d", desc: "Bell up pair", tempo: 140, style: 1, voices: vec![sv(Bell, 0, vec![m(72, 0.0, 0.12), m(77, 0.2, 0.4)])] },
        Single { name: "done-c", desc: "Brass fanfare plus bass", tempo: 140, style: 1, voices: vec![sv(Brass, 0, vec![m(67, 0.0, 0.15), m(72, 0.2, 0.15), m(76, 0.4, 0.15), m(79, 0.6, 0.5)]), sv(FmBass, 0, vec![m(43, 0.0, 0.3), m(43, 0.6, 0.5)])] },
        // ---- set 3: soft textured ----
    ];
    assert_eq!(defs.len(), 3);
    build_singles(defs)
}

fn build_singles(defs: Vec<Single>) -> BTreeMap<String, MelodyBody> {
    let mut out = BTreeMap::new();
    for spec in &defs {
        let name = spec.name;
        assert!(name.len() <= 32, "{name} too long");
        let mut pmap: BTreeMap<(usize, u8), usize> = BTreeMap::new();
        let mut pads: Vec<Pad> = Vec::new();
        for (voice_idx, voice) in spec.voices.iter().enumerate() {
            let (lo, hi) = voice.inst.note_range();
            for (p, _, _) in &voice.notes {
                let P::M(n) = p;
                let base = *n as i32;
                let midi = base + voice.shift;
                assert!((lo as i32..=hi as i32).contains(&midi), "{name}: {midi} out of {:?} range {lo}-{hi}", voice.inst);
                let midi = midi as u8;
                if let std::collections::btree_map::Entry::Vacant(e) = pmap.entry((voice_idx, midi)) {
                    let (pan, reso) = set_tweaks(spec.style, pads.len());
                    e.insert(pads.len());
                    pads.push(Pad { instrument: voice.inst, note: midi, tweaks: Tweaks { pan, reso, ..Tweaks::default() } });
                }
            }
        }
        assert!(pads.len() <= 12, "{name}: too many pads");
        let lead = spec.voices[0].inst;
        let (llo, lhi) = lead.note_range();
        let mut fill_note = pads[0].note as i32;
        while pads.len() < 12 {
            fill_note += 1;
            let nn = fill_note.clamp(llo as i32, lhi as i32) as u8;
            let (pan, reso) = set_tweaks(spec.style, pads.len());
            pads.push(Pad { instrument: lead, note: nn, tweaks: Tweaks { pan, reso, ..Tweaks::default() } });
        }
        let kit = Kit { grid: [3, 4], pads };
        let mut events: Vec<Event> = Vec::new();
        for (voice_idx, voice) in spec.voices.iter().enumerate() {
            for (p, s, l) in &voice.notes {
                let P::M(n) = p;
                let base = *n as i32;
                let midi = (base + voice.shift) as u8;
                let pad = pmap[&(voice_idx, midi)];
                events.push(Event { start: (s * 96.0).round() as u32, len: (l * 96.0).round().max(1.0) as u32, pad });
            }
        }
        events.sort_by_key(|e| e.start);
        let body = MelodyBody { description: spec.desc.to_string(), tempo: spec.tempo, volume: 1.0, repeat: Repeat::default(), kit, events };
        let problems = check_melody_strict(name, &body);
        assert!(problems.is_empty(), "{name}: {problems:?}");
        let end_sec = body.events.iter().map(|e| (e.start + e.len) as f32 * 60.0 / spec.tempo as f32 / 96.0).fold(0.0, f32::max);
        assert!((1.0..=3.0).contains(&(end_sec + 1.0)), "{name}: duration out of 1-3s");
        out.insert(name.to_string(), body);
    }
    out
}
