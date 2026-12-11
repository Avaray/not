use crate::cli::Cli;
use crate::model::*;
use std::path::Path;

pub fn run(data_dir: &Path, cli: &Cli) -> i32 {
    if let Some(path) = &cli.import {
        return import_file(data_dir, path, cli.overwrite);
    }
    if let Some(names) = &cli.export {
        return export_bundle(data_dir, names, cli.output.as_deref());
    }
    1
}

fn export_bundle(data_dir: &Path, names: &[String], output: Option<&Path>) -> i32 {
    let Some(output) = output else {
        eprintln!("missing -o FILE for --export");
        return 1;
    };
    let factory = Factory::embedded();
    let (config, warnings) = match load_config(data_dir) {
        Ok(loaded) => loaded,
        Err(error @ (DataError::CorruptConfig { .. } | DataError::UnsupportedConfigVersion { .. })) => {
            eprintln!("{error}");
            return 3;
        }
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
    let mut targets: Vec<String> = Vec::new();
    if names.is_empty() {
        targets = list_names(data_dir, MELODIES_DIR).0;
    } else {
        for name in names {
            if let Some(command) = config.commands.get(name) {
                targets.push(command.melody.clone());
            } else if data_dir.join(MELODIES_DIR).join(format!("{name}.json")).is_file() {
                targets.push(name.clone());
            } else if factory.melodies.contains_key(name) {
                eprintln!("warning: '{name}' is a factory melody, skipped");
            } else {
                eprintln!("unknown command or melody '{name}'");
                return 1;
            }
        }
    }
    targets.sort();
    targets.dedup();
    let mut entries: Vec<(String, MelodyBody)> = Vec::new();
    for name in targets {
        match load_melody(data_dir, &name) {
            Ok((body, _)) => entries.push((name, body)),
            Err(error) => eprintln!("warning: cannot load '{name}': {error}"),
        }
    }
    if entries.is_empty() {
        eprintln!("nothing to export");
        return 1;
    }
    match std::fs::write(output, write_bundle(&entries)) {
        Ok(()) => {
            println!("exported {} {} to {}", entries.len(), if entries.len() == 1 { "melody" } else { "melodies" }, output.display());
            0
        }
        Err(error) => {
            eprintln!("cannot write '{}': {error}", output.display());
            1
        }
    }
}

fn import_file(data_dir: &Path, path: &Path, overwrite: bool) -> i32 {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("cannot read '{}': {error}", path.display());
            return 1;
        }
    };
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("imported").to_string();
    match detect_format(&bytes) {
        Ok(FileKind::Melody) => match parse_melody_bytes(&bytes) {
            Ok((body, warnings)) => {
                print_warnings(&warnings);
                import_melody(data_dir, &stem, body, overwrite)
            }
            Err(error) => reject(error),
        },
        Ok(FileKind::Sound) => match parse_sound_bytes(&bytes) {
            Ok((pad, warnings)) => {
                print_warnings(&warnings);
                import_named(data_dir, SOUNDS_DIR, &stem, overwrite, |name| save_sound(data_dir, name, &pad).map_err(|e| e.to_string()), "sound")
            }
            Err(error) => reject(error),
        },
        Ok(FileKind::Preset) => match parse_preset_bytes(&bytes) {
            Ok((kit, warnings)) => {
                print_warnings(&warnings);
                import_named(data_dir, PRESETS_DIR, &stem, overwrite, |name| save_preset(data_dir, name, &kit).map_err(|e| e.to_string()), "preset")
            }
            Err(error) => reject(error),
        },
        Ok(FileKind::Bundle) => match parse_bundle_bytes(&bytes) {
            Ok((entries, warnings)) => {
                print_warnings(&warnings);
                let mut count = 0;
                for entry in entries {
                    if import_melody_inner(data_dir, &entry.name, entry.body, overwrite) {
                        count += 1;
                    }
                }
                println!("imported {count} {} from {}", if count == 1 { "melody" } else { "melodies" }, path.display());
                0
            }
            Err(error) => reject(error),
        },
        Err(error) => reject(error),
    }
}

fn reject(error: ImportError) -> i32 {
    eprintln!("import rejected: {error}");
    1
}

fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
}

fn target_name(data_dir: &Path, subdir: &str, base: &str, overwrite: bool) -> Option<String> {
    if !is_valid_name(base) {
        return None;
    }
    if overwrite || !data_dir.join(subdir).join(format!("{base}.json")).exists() {
        return Some(base.to_string());
    }
    for i in 2..10000 {
        let candidate = format!("{base}_{i}");
        if !data_dir.join(subdir).join(format!("{candidate}.json")).exists() {
            return Some(candidate);
        }
    }
    None
}

fn import_named(data_dir: &Path, subdir: &str, base: &str, overwrite: bool, save: impl FnOnce(&str) -> Result<(), String>, kind: &str) -> i32 {
    let Some(name) = target_name(data_dir, subdir, base, overwrite) else {
        eprintln!("cannot pick a file name for '{base}'");
        return 1;
    };
    match save(&name) {
        Ok(()) => {
            println!("imported {kind} '{name}'");
            0
        }
        Err(error) => {
            eprintln!("cannot save '{name}': {error}");
            1
        }
    }
}

fn import_melody_inner(data_dir: &Path, base: &str, body: MelodyBody, overwrite: bool) -> bool {
    let Some(name) = target_name(data_dir, MELODIES_DIR, base, overwrite) else { return false };
    if save_melody(data_dir, &name, &body).is_err() {
        return false;
    }
    if let Ok((mut config, _)) = load_config(data_dir)
        && ensure_free_command(&mut config, &name)
    {
        let _ = save_config(data_dir, &config);
    }
    true
}

fn import_melody(data_dir: &Path, base: &str, body: MelodyBody, overwrite: bool) -> i32 {
    let Some(name) = target_name(data_dir, MELODIES_DIR, base, overwrite) else {
        eprintln!("cannot pick a file name for '{base}'");
        return 1;
    };
    match save_melody(data_dir, &name, &body) {
        Ok(()) => {
            if let Ok((mut config, _)) = load_config(data_dir)
                && ensure_free_command(&mut config, &name)
            {
                let _ = save_config(data_dir, &config);
            }
            println!("imported melody '{name}'");
            0
        }
        Err(error) => {
            eprintln!("cannot save '{name}': {error}");
            1
        }
    }
}
