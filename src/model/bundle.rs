use crate::model::{types::*, validate::*};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Melody,
    Sound,
    Preset,
    Bundle,
}

#[derive(Debug, Error)]
pub enum ImportError {
    #[error("file is {size} bytes, larger than the {IMPORT_MAX_BYTES} byte limit")]
    TooLarge { size: usize },
    #[error("invalid JSON: {message}")]
    InvalidJson { message: String },
    #[error("unknown format '{found}', expected one of: {FORMAT_MELODY}, {FORMAT_SOUND}, {FORMAT_PRESET}, {FORMAT_BUNDLE}")]
    UnknownFormat { found: String },
    #[error("unsupported file version {found}, newest supported is {FORMAT_VERSION}")]
    UnsupportedVersion { found: u32 },
    #[error("bundle holds {count} melodies, more than the {BUNDLE_MAX_MELODIES} limit")]
    TooManyMelodies { count: usize },
    #[error("'{name}' is invalid: {problems:?}")]
    Validation { name: String, problems: Vec<String> },
}

pub fn detect_format(bytes: &[u8]) -> Result<FileKind, ImportError> {
    if bytes.len() > IMPORT_MAX_BYTES {
        return Err(ImportError::TooLarge { size: bytes.len() });
    }
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| ImportError::InvalidJson { message: e.to_string() })?;
    let format = value.get("format").and_then(|f| f.as_str()).unwrap_or("(missing)").to_string();
    match format.as_str() {
        FORMAT_MELODY => Ok(FileKind::Melody),
        FORMAT_SOUND => Ok(FileKind::Sound),
        FORMAT_PRESET => Ok(FileKind::Preset),
        FORMAT_BUNDLE => Ok(FileKind::Bundle),
        _ => Err(ImportError::UnknownFormat { found: format }),
    }
}

fn tweak_warnings(bytes: &[u8]) -> Vec<String> {
    let value: serde_json::Value = match serde_json::from_slice(bytes) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    unknown_tweak_keys(&value).into_iter().map(|key| format!("unknown tweak '{key}' ignored")).collect()
}

fn check_version(version: u32) -> Result<(), ImportError> {
    if version != FORMAT_VERSION {
        return Err(ImportError::UnsupportedVersion { found: version });
    }
    Ok(())
}

pub fn parse_melody_bytes(bytes: &[u8]) -> Result<(MelodyBody, Vec<String>), ImportError> {
    let file: MelodyFile = serde_json::from_slice(bytes).map_err(|e| ImportError::InvalidJson { message: e.to_string() })?;
    check_version(file.version)?;
    let problems = check_melody_strict("(file)", &file.body);
    if !problems.is_empty() {
        return Err(ImportError::Validation { name: "(file)".to_string(), problems });
    }
    Ok((file.body, tweak_warnings(bytes)))
}

pub fn parse_sound_bytes(bytes: &[u8]) -> Result<(Pad, Vec<String>), ImportError> {
    let file: SoundFile = serde_json::from_slice(bytes).map_err(|e| ImportError::InvalidJson { message: e.to_string() })?;
    check_version(file.version)?;
    let pad = Pad { instrument: file.instrument, note: file.note, tweaks: file.tweaks };
    let problems = check_pad_strict("(file)", &pad);
    if !problems.is_empty() {
        return Err(ImportError::Validation { name: "(file)".to_string(), problems });
    }
    Ok((pad, tweak_warnings(bytes)))
}

pub fn parse_preset_bytes(bytes: &[u8]) -> Result<(Kit, Vec<String>), ImportError> {
    let file: PresetFile = serde_json::from_slice(bytes).map_err(|e| ImportError::InvalidJson { message: e.to_string() })?;
    check_version(file.version)?;
    let kit = Kit { grid: file.grid, pads: file.pads };
    let problems = check_kit_strict("(file)", &kit);
    if !problems.is_empty() {
        return Err(ImportError::Validation { name: "(file)".to_string(), problems });
    }
    Ok((kit, tweak_warnings(bytes)))
}

pub fn parse_bundle_bytes(bytes: &[u8]) -> Result<(Vec<NamedMelody>, Vec<String>), ImportError> {
    let file: BundleFile = serde_json::from_slice(bytes).map_err(|e| ImportError::InvalidJson { message: e.to_string() })?;
    check_version(file.version)?;
    if file.melodies.len() > BUNDLE_MAX_MELODIES {
        return Err(ImportError::TooManyMelodies { count: file.melodies.len() });
    }
    for entry in &file.melodies {
        if !is_valid_name(&entry.name) {
            return Err(ImportError::Validation { name: entry.name.clone(), problems: vec!["invalid name".to_string()] });
        }
        let problems = check_melody_strict(&entry.name, &entry.body);
        if !problems.is_empty() {
            return Err(ImportError::Validation { name: entry.name.clone(), problems });
        }
    }
    Ok((file.melodies, tweak_warnings(bytes)))
}

pub fn write_bundle(entries: &[(String, MelodyBody)]) -> String {
    let melodies = entries.iter().map(|(name, body)| NamedMelody { name: name.clone(), body: body.clone() }).collect();
    let bundle = BundleFile { format: FORMAT_BUNDLE.to_string(), version: FORMAT_VERSION, melodies };
    serde_json::to_string_pretty(&bundle).unwrap_or_else(|_| "{}".to_string())
}

pub fn check_melody_strict(name: &str, body: &MelodyBody) -> Vec<String> {
    let mut problems = Vec::new();
    if !is_valid_name(name) && name != "(file)" {
        problems.push("invalid name".to_string());
    }
    if body.tempo < TEMPO_MIN || body.tempo > TEMPO_MAX {
        problems.push(format!("tempo {} outside {TEMPO_MIN}..={TEMPO_MAX}", body.tempo));
    }
    if !(0.0..=1.0).contains(&body.volume) {
        problems.push(format!("volume {} outside 0..=1", body.volume));
    }
    if body.repeat.count < REPEAT_MIN || body.repeat.count > REPEAT_MAX {
        problems.push(format!("repeat.count {} outside {REPEAT_MIN}..={REPEAT_MAX}", body.repeat.count));
    }
    if body.repeat.gap_ms > GAP_MAX_MS {
        problems.push(format!("repeat.gap_ms {} above {GAP_MAX_MS}", body.repeat.gap_ms));
    }
    problems.extend(check_kit_strict(name, &body.kit));
    if body.events.len() > EVENTS_MAX {
        problems.push(format!("{} events, more than {EVENTS_MAX}", body.events.len()));
    }
    for (i, event) in body.events.iter().enumerate() {
        if event.len == 0 {
            problems.push(format!("event {i} has zero length"));
        }
        if event.pad >= body.kit.pads.len() {
            problems.push(format!("event {i} pad {} out of range", event.pad));
        }
    }
    problems
}

pub fn check_kit_strict(name: &str, kit: &Kit) -> Vec<String> {
    let mut problems = Vec::new();
    if kit.grid[0] < GRID_ROWS_MIN || kit.grid[0] > GRID_ROWS_MAX {
        problems.push(format!("grid rows {} outside {GRID_ROWS_MIN}..={GRID_ROWS_MAX}", kit.grid[0]));
    }
    if kit.grid[1] < GRID_COLS_MIN || kit.grid[1] > GRID_COLS_MAX {
        problems.push(format!("grid cols {} outside {GRID_COLS_MIN}..={GRID_COLS_MAX}", kit.grid[1]));
    }
    let expected = (kit.grid[0] * kit.grid[1]) as usize;
    if kit.pads.len() != expected {
        problems.push(format!("{} pads, expected {expected} for grid {:?}", kit.pads.len(), kit.grid));
    }
    for (i, pad) in kit.pads.iter().enumerate() {
        for problem in check_pad_strict(&format!("{name} pad {i}"), pad) {
            problems.push(problem);
        }
    }
    problems
}

pub fn check_pad_strict(name: &str, pad: &Pad) -> Vec<String> {
    let mut problems = Vec::new();
    let (lo, hi) = pad.instrument.note_range();
    if pad.note < lo || pad.note > hi {
        problems.push(format!("{name} note {} outside {}..={hi} for {}", pad.note, lo, pad.instrument.as_str()));
    }
    for (key, value) in [("level", pad.tweaks.level), ("brightness", pad.tweaks.brightness), ("decay", pad.tweaks.decay), ("detune", pad.tweaks.detune), ("grit", pad.tweaks.grit)] {
        if value > TWEAK_MAX {
            problems.push(format!("{name} tweak {key} {value} above {TWEAK_MAX}"));
        }
    }
    problems
}
