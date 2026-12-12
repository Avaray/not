use crate::engine::{LayeredVoice, VoiceParams};
use crate::model::types::*;

pub const TICKS_PER_QUARTER: u32 = 96;
pub const TEMPO_MIN: u32 = 60;
pub const TEMPO_MAX: u32 = 200;
pub const REPEAT_MIN: u32 = 1;
pub const REPEAT_MAX: u32 = 10;
pub const GAP_MAX_MS: u32 = 5000;
pub const EVENTS_MAX: usize = 1024;
pub const NAME_MAX_LEN: usize = 32;
pub const TWEAK_MAX: u8 = 100;
pub const IMPORT_MAX_BYTES: usize = 1_000_000;
pub const BUNDLE_MAX_MELODIES: usize = 200;
pub const LIBRARY_MAX_FILES: usize = 1000;
pub const GRID_ROWS_MIN: u32 = 2;
pub const GRID_ROWS_MAX: u32 = 3;
pub const GRID_COLS_MIN: u32 = 3;
pub const GRID_COLS_MAX: u32 = 5;
pub const MAX_QUEUE_MIN: u32 = 1;
pub const MAX_QUEUE_MAX: u32 = 100;

pub fn is_valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > NAME_MAX_LEN || name.starts_with('-') {
        return false;
    }
    name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub fn default_pad() -> Pad {
    Pad { instrument: InstrumentId::Blip, note: 84, tweaks: Tweaks::default(), voice: None, sound: None }
}

fn clamped<T: PartialOrd + Copy>(value: T, min: T, max: T, what: &str, warnings: &mut Vec<String>) -> T {
    if value < min {
        warnings.push(format!("{what} clamped up to minimum"));
        min
    } else if value > max {
        warnings.push(format!("{what} clamped down to maximum"));
        max
    } else {
        value
    }
}

pub fn sanitize_config(config: &mut ConfigFile) -> Vec<String> {
    let mut warnings = Vec::new();
    config.settings.master_volume = clamped(config.settings.master_volume, 0.0, 1.0, "settings.master_volume", &mut warnings);
    config.settings.max_queue = clamped(config.settings.max_queue, MAX_QUEUE_MIN, MAX_QUEUE_MAX, "settings.max_queue", &mut warnings);
    if config.settings.max_queue_seconds == 0 {
        warnings.push("settings.max_queue_seconds clamped up to minimum".to_string());
        config.settings.max_queue_seconds = 1;
    }
    if config.settings.idle_timeout_s == 0 {
        warnings.push("settings.idle_timeout_s clamped up to minimum".to_string());
        config.settings.idle_timeout_s = 1;
    }
    let bad_keys: Vec<String> = config.commands.keys().filter(|k| !is_valid_name(k)).cloned().collect();
    for key in &bad_keys {
        warnings.push(format!("command '{key}' has an invalid name and was dropped"));
        config.commands.remove(key);
    }
    let bad_targets: Vec<String> = config.commands.iter().filter(|(_, c)| !is_valid_name(&c.melody)).map(|(k, _)| k.clone()).collect();
    for key in &bad_targets {
        warnings.push(format!("command '{key}' points to an invalid melody name and was dropped"));
        config.commands.remove(key);
    }
    for (name, command) in config.commands.iter_mut() {
        if let Some(repeat) = command.repeat.as_mut() {
            repeat.count = clamped(repeat.count, REPEAT_MIN, REPEAT_MAX, &format!("command '{name}' repeat.count"), &mut warnings);
            repeat.gap_ms = clamped(repeat.gap_ms, 0, GAP_MAX_MS, &format!("command '{name}' repeat.gap_ms"), &mut warnings);
        }
        if let Some(volume) = command.volume.as_mut() {
            *volume = clamped(*volume, 0.0, 1.0, &format!("command '{name}' volume"), &mut warnings);
        }
    }
    warnings
}

pub fn sanitize_melody(body: &mut MelodyBody) -> Vec<String> {
    let mut warnings = Vec::new();
    body.tempo = clamped(body.tempo, TEMPO_MIN, TEMPO_MAX, "tempo", &mut warnings);
    body.volume = clamped(body.volume, 0.0, 1.0, "volume", &mut warnings);
    body.repeat.count = clamped(body.repeat.count, REPEAT_MIN, REPEAT_MAX, "repeat.count", &mut warnings);
    body.repeat.gap_ms = clamped(body.repeat.gap_ms, 0, GAP_MAX_MS, "repeat.gap_ms", &mut warnings);
    sanitize_kit(&mut body.kit, &mut warnings);
    if body.events.len() > EVENTS_MAX {
        warnings.push(format!("events truncated to {EVENTS_MAX}"));
        body.events.truncate(EVENTS_MAX);
    }
    let pad_count = body.kit.pads.len();
    let before = body.events.len();
    body.events.retain(|e| e.len > 0 && e.pad < pad_count);
    if body.events.len() != before {
        warnings.push("dropped events with zero length or pad index out of range".to_string());
    }
    warnings
}

pub fn sanitize_kit(kit: &mut Kit, warnings: &mut Vec<String>) {
    kit.grid[0] = clamped(kit.grid[0], GRID_ROWS_MIN, GRID_ROWS_MAX, "kit.grid rows", warnings);
    kit.grid[1] = clamped(kit.grid[1], GRID_COLS_MIN, GRID_COLS_MAX, "kit.grid cols", warnings);
    let expected = (kit.grid[0] * kit.grid[1]) as usize;
    if kit.pads.len() > expected {
        warnings.push(format!("kit has {} pads, truncated to {expected}", kit.pads.len()));
        kit.pads.truncate(expected);
    }
    while kit.pads.len() < expected {
        kit.pads.push(default_pad());
    }
    if kit.pads.len() != expected {
        warnings.push(format!("kit padded to {expected} pads"));
    }
    for (i, pad) in kit.pads.iter_mut().enumerate() {
        // Custom voices play the full MIDI range; the fallback id is only a label.
        if pad.voice.is_none() {
            let (lo, hi) = pad.instrument.note_range();
            let note = clamped(pad.note, lo, hi, &format!("pad {i} note"), warnings);
            pad.note = note;
        }
        sanitize_tweaks(&mut pad.tweaks, &format!("pad {i}"), warnings);
        if let Some(voice) = pad.voice.as_mut() {
            sanitize_voice(voice, &format!("pad {i} voice"), warnings);
        }
        if pad.sound.as_ref().is_some_and(|s| !is_valid_name(s)) {
            warnings.push(format!("pad {i} sound name cleared"));
            pad.sound = None;
        }
    }
}

/// Clamp the custom-voice fields that can destabilize the render (runaway
/// resonance, Karplus-Strong growth above unity). JSON already guarantees
/// finite numbers; the engine clamps the rest defensively at the use site.
pub fn sanitize_voice(voice: &mut LayeredVoice, what: &str, warnings: &mut Vec<String>) {
    fn sanitize_params(p: &mut VoiceParams, what: &str, warnings: &mut Vec<String>) {
        p.sustain_level = clamped(p.sustain_level, 0.0, 1.0, &format!("{what} sustain_level"), warnings);
        p.resonance = clamped(p.resonance, 0.0, 1.0, &format!("{what} resonance"), warnings);
        p.fm_sustain = clamped(p.fm_sustain, 0.0, 1.0, &format!("{what} fm_sustain"), warnings);
        p.noise_sustain = clamped(p.noise_sustain, 0.0, 1.0, &format!("{what} noise_sustain"), warnings);
        p.karplus_damping = clamped(p.karplus_damping, 0.0, 1.0, &format!("{what} karplus_damping"), warnings);
    }
    sanitize_params(&mut voice.main, what, warnings);
    if let Some(sub) = voice.sub.as_mut() {
        sanitize_params(&mut sub.params, &format!("{what} sub"), warnings);
    }
}

pub fn sanitize_tweaks(tweaks: &mut Tweaks, what: &str, warnings: &mut Vec<String>) {
    tweaks.level = clamped(tweaks.level, 0, TWEAK_MAX, &format!("{what} tweaks.level"), warnings);
    tweaks.brightness = clamped(tweaks.brightness, 0, TWEAK_MAX, &format!("{what} tweaks.brightness"), warnings);
    tweaks.decay = clamped(tweaks.decay, 0, TWEAK_MAX, &format!("{what} tweaks.decay"), warnings);
    tweaks.detune = clamped(tweaks.detune, 0, TWEAK_MAX, &format!("{what} tweaks.detune"), warnings);
    tweaks.grit = clamped(tweaks.grit, 0, TWEAK_MAX, &format!("{what} tweaks.grit"), warnings);
    tweaks.pan = clamped(tweaks.pan, 0, TWEAK_MAX, &format!("{what} tweaks.pan"), warnings);
    tweaks.reso = clamped(tweaks.reso, 0, TWEAK_MAX, &format!("{what} tweaks.reso"), warnings);
}

pub fn unknown_tweak_keys(value: &serde_json::Value) -> Vec<String> {
    const KNOWN: [&str; 7] = ["level", "brightness", "decay", "detune", "grit", "pan", "reso"];
    let mut out = Vec::new();
    collect_tweaks(value, &mut out);
    out.sort();
    out.dedup();
    out.into_iter().filter(|k| !KNOWN.contains(&k.as_str())).collect()
}

fn collect_tweaks(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                if key == "tweaks" {
                    if let serde_json::Value::Object(tweaks) = val {
                        out.extend(tweaks.keys().cloned());
                    }
                } else {
                    collect_tweaks(val, out);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_tweaks(item, out);
            }
        }
        _ => {}
    }
}
