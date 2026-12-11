use crate::model::{factory::Factory, types::*, validate::*};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const ENV_DATA_DIR: &str = "NOT_DATA_DIR";
pub const CONFIG_NAME: &str = "config.json";
pub const MELODIES_DIR: &str = "melodies";
pub const PRESETS_DIR: &str = "presets";
pub const SOUNDS_DIR: &str = "sounds";
pub const SOCKET_NAME: &str = "daemon.sock";

#[derive(Debug, Error)]
pub enum DataError {
    #[error("cannot use data dir {path}: {source}")]
    DataDir {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("config file {path} is corrupt: {message}")]
    CorruptConfig { path: PathBuf, message: String },
    #[error("unsupported config version {found}, newest supported is {FORMAT_VERSION}")]
    UnsupportedConfigVersion { found: u32 },
    #[error("melody '{name}' not found")]
    MelodyNotFound { name: String },
    #[error("file {path} is corrupt: {message}")]
    CorruptFile { path: PathBuf, message: String },
    #[error("unsupported file version {found} in {path}, newest supported is {FORMAT_VERSION}")]
    UnsupportedFileVersion { path: PathBuf, found: u32 },
    #[error("file {path} has wrong format '{found}', expected '{expected}'")]
    WrongFormat { path: PathBuf, found: String, expected: &'static str },
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

pub fn data_dir(cli_override: Option<&Path>) -> PathBuf {
    if let Some(dir) = cli_override {
        return dir.to_path_buf();
    }
    if let Ok(dir) = std::env::var(ENV_DATA_DIR)
        && !dir.trim().is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Some(dir) = directories::ProjectDirs::from("", "", "not") {
        return dir.config_dir().to_path_buf();
    }
    std::env::temp_dir().join("not")
}

pub fn socket_path(data_dir: &Path) -> PathBuf {
    data_dir.join(SOCKET_NAME)
}

pub fn ensure_layout(data_dir: &Path) -> Result<(), DataError> {
    for sub in ["", MELODIES_DIR, PRESETS_DIR, SOUNDS_DIR] {
        let dir = data_dir.join(sub);
        fs::create_dir_all(&dir).map_err(|source| DataError::DataDir { path: dir.clone(), source })?;
    }
    Ok(())
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), DataError> {
    let tmp = path.with_extension(format!("json.tmp{}", std::process::id()));
    fs::write(&tmp, bytes).map_err(|source| DataError::Write { path: tmp.clone(), source })?;
    fs::rename(&tmp, path).map_err(|source| DataError::Write { path: path.to_path_buf(), source })?;
    Ok(())
}

pub fn seed_config(factory: &Factory) -> ConfigFile {
    const COMMANDS: [&str; 6] = ["start", "step", "done", "question", "warning", "error"];
    let commands = COMMANDS.into_iter().filter(|name| factory.melodies.contains_key(&format!("{name}-a"))).map(|name| (name.to_string(), Command { melody: format!("{name}-a"), repeat: None, volume: None })).collect();
    ConfigFile { version: FORMAT_VERSION, settings: Settings::default(), commands }
}

pub fn load_config(data_dir: &Path) -> Result<(ConfigFile, Vec<String>), DataError> {
    ensure_layout(data_dir)?;
    let path = data_dir.join(CONFIG_NAME);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            let config = seed_config(&Factory::embedded());
            save_config(data_dir, &config)?;
            return Ok((config, Vec::new()));
        }
        Err(source) => return Err(DataError::Read { path, source }),
    };
    let mut config: ConfigFile = serde_json::from_slice(&bytes).map_err(|e| DataError::CorruptConfig { path: path.clone(), message: e.to_string() })?;
    if config.version > FORMAT_VERSION {
        return Err(DataError::UnsupportedConfigVersion { found: config.version });
    }
    if config.version < FORMAT_VERSION {
        migrate_config(&mut config);
    }
    let mut warnings = sanitize_config(&mut config);
    for (name, command) in seed_config(&Factory::embedded()).commands {
        if let std::collections::btree_map::Entry::Vacant(e) = config.commands.entry(name) {
            warnings.push(format!("command '{}' seeded to factory default '{}'", e.key(), command.melody));
            e.insert(command);
        }
    }
    if !warnings.is_empty() {
        save_config(data_dir, &config)?;
    }
    Ok((config, warnings))
}

fn migrate_config(config: &mut ConfigFile) {
    config.version = FORMAT_VERSION;
}

pub fn save_config(data_dir: &Path, config: &ConfigFile) -> Result<(), DataError> {
    ensure_layout(data_dir)?;
    let path = data_dir.join(CONFIG_NAME);
    let bytes = serde_json::to_vec_pretty(config).map_err(|e| DataError::CorruptConfig { path: path.clone(), message: e.to_string() })?;
    atomic_write(&path, &bytes)
}

pub fn load_melody(data_dir: &Path, name: &str) -> Result<(MelodyBody, Vec<String>), DataError> {
    let path = data_dir.join(MELODIES_DIR).join(format!("{name}.json"));
    let bytes = fs::read(&path).map_err(|source| if source.kind() == io::ErrorKind::NotFound { DataError::MelodyNotFound { name: name.to_string() } } else { DataError::Read { path: path.clone(), source } })?;
    let file: MelodyFile = serde_json::from_slice(&bytes).map_err(|e| DataError::CorruptFile { path: path.clone(), message: e.to_string() })?;
    if file.format != FORMAT_MELODY {
        return Err(DataError::WrongFormat { path, found: file.format, expected: FORMAT_MELODY });
    }
    if file.version > FORMAT_VERSION {
        return Err(DataError::UnsupportedFileVersion { path, found: file.version });
    }
    let mut body = file.body;
    let warnings = sanitize_melody(&mut body);
    Ok((body, warnings))
}

pub fn save_melody(data_dir: &Path, name: &str, body: &MelodyBody) -> Result<(), DataError> {
    ensure_layout(data_dir)?;
    let path = data_dir.join(MELODIES_DIR).join(format!("{name}.json"));
    let file = MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body: body.clone() };
    let bytes = serde_json::to_vec_pretty(&file).map_err(|e| DataError::CorruptFile { path: path.clone(), message: e.to_string() })?;
    atomic_write(&path, &bytes)
}

pub fn load_sound(data_dir: &Path, name: &str) -> Result<(Pad, Vec<String>), DataError> {
    let path = data_dir.join(SOUNDS_DIR).join(format!("{name}.json"));
    let bytes = fs::read(&path).map_err(|source| DataError::Read { path: path.clone(), source })?;
    let file: SoundFile = serde_json::from_slice(&bytes).map_err(|e| DataError::CorruptFile { path: path.clone(), message: e.to_string() })?;
    if file.format != FORMAT_SOUND {
        return Err(DataError::WrongFormat { path, found: file.format, expected: FORMAT_SOUND });
    }
    if file.version > FORMAT_VERSION {
        return Err(DataError::UnsupportedFileVersion { path, found: file.version });
    }
    let mut pad = Pad { instrument: file.instrument, note: file.note, tweaks: file.tweaks };
    let mut warnings = Vec::new();
    let (lo, hi) = pad.instrument.note_range();
    if pad.note < lo || pad.note > hi {
        warnings.push(format!("note clamped to {}..={hi}", lo));
        pad.note = pad.note.clamp(lo, hi);
    }
    sanitize_tweaks(&mut pad.tweaks, "sound", &mut warnings);
    Ok((pad, warnings))
}

pub fn save_sound(data_dir: &Path, name: &str, pad: &Pad) -> Result<(), DataError> {
    ensure_layout(data_dir)?;
    let path = data_dir.join(SOUNDS_DIR).join(format!("{name}.json"));
    let file = SoundFile { format: FORMAT_SOUND.to_string(), version: FORMAT_VERSION, instrument: pad.instrument, note: pad.note, tweaks: pad.tweaks };
    let bytes = serde_json::to_vec_pretty(&file).map_err(|e| DataError::CorruptFile { path: path.clone(), message: e.to_string() })?;
    atomic_write(&path, &bytes)
}

pub fn load_preset(data_dir: &Path, name: &str) -> Result<(Kit, Vec<String>), DataError> {
    let path = data_dir.join(PRESETS_DIR).join(format!("{name}.json"));
    let bytes = fs::read(&path).map_err(|source| DataError::Read { path: path.clone(), source })?;
    let file: PresetFile = serde_json::from_slice(&bytes).map_err(|e| DataError::CorruptFile { path: path.clone(), message: e.to_string() })?;
    if file.format != FORMAT_PRESET {
        return Err(DataError::WrongFormat { path, found: file.format, expected: FORMAT_PRESET });
    }
    if file.version > FORMAT_VERSION {
        return Err(DataError::UnsupportedFileVersion { path, found: file.version });
    }
    let mut kit = Kit { grid: file.grid, pads: file.pads };
    let mut warnings = Vec::new();
    sanitize_kit(&mut kit, &mut warnings);
    Ok((kit, warnings))
}

pub fn save_preset(data_dir: &Path, name: &str, kit: &Kit) -> Result<(), DataError> {
    ensure_layout(data_dir)?;
    let path = data_dir.join(PRESETS_DIR).join(format!("{name}.json"));
    let file = PresetFile { format: FORMAT_PRESET.to_string(), version: FORMAT_VERSION, grid: kit.grid, pads: kit.pads.clone() };
    let bytes = serde_json::to_vec_pretty(&file).map_err(|e| DataError::CorruptFile { path: path.clone(), message: e.to_string() })?;
    atomic_write(&path, &bytes)
}

pub fn list_names(data_dir: &Path, subdir: &str) -> (Vec<String>, Option<String>) {
    let mut names = Vec::new();
    let dir = data_dir.join(subdir);
    let entries = fs::read_dir(&dir).map(|entries| entries.filter_map(|e| e.ok()).collect::<Vec<_>>()).unwrap_or_default();
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && is_valid_name(stem)
        {
            names.push(stem.to_string());
        }
    }
    names.sort();
    if names.len() > LIBRARY_MAX_FILES {
        names.truncate(LIBRARY_MAX_FILES);
        return (names, Some(format!("{subdir} has more than {LIBRARY_MAX_FILES} files, extras ignored")));
    }
    (names, None)
}

pub fn load_user_or_factory(data_dir: &Path, factory: &Factory, name: &str) -> Result<MelodyBody, DataError> {
    match load_melody(data_dir, name) {
        Ok((body, _)) => Ok(body),
        Err(DataError::MelodyNotFound { .. }) => factory
            .melodies
            .get(name)
            .cloned()
            .map(|mut body| {
                sanitize_melody(&mut body);
                body
            })
            .ok_or(DataError::MelodyNotFound { name: name.to_string() }),
        Err(other) => Err(other),
    }
}

pub fn ensure_free_command(config: &mut ConfigFile, melody: &str) -> bool {
    if config.commands.contains_key(melody) {
        return false;
    }
    config.commands.insert(melody.to_string(), Command { melody: melody.to_string(), repeat: None, volume: None });
    true
}

pub fn resolve_melody(data_dir: &Path, name: &str, factory: &Factory) -> Result<(MelodyBody, Vec<String>), DataError> {
    match load_melody(data_dir, name) {
        Ok(found) => Ok(found),
        Err(DataError::MelodyNotFound { .. }) => match factory.melodies.get(name) {
            Some(body) => {
                let mut body = body.clone();
                let warnings = sanitize_melody(&mut body);
                Ok((body, warnings))
            }
            None => Err(DataError::MelodyNotFound { name: name.to_string() }),
        },
        Err(other) => Err(other),
    }
}
