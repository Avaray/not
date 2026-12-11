use crate::model::types::*;
use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/factory_data.rs"));

#[derive(Debug, Clone, Default)]
pub struct Factory {
    pub melodies: BTreeMap<String, MelodyBody>,
    pub presets: BTreeMap<String, PresetFile>,
    pub sounds: BTreeMap<String, SoundFile>,
}

impl Factory {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn embedded() -> Self {
        let mut factory = Self::empty();
        for (kind, name, json) in FACTORY_FILES {
            match *kind {
                "melodies" => {
                    let file: MelodyFile = serde_json::from_str(json).unwrap_or_else(|e| panic!("factory melody '{name}' is corrupt: {e}"));
                    factory.melodies.insert(name.to_string(), file.body);
                }
                "presets" => {
                    let file: PresetFile = serde_json::from_str(json).unwrap_or_else(|e| panic!("factory preset '{name}' is corrupt: {e}"));
                    factory.presets.insert(name.to_string(), file);
                }
                "sounds" => {
                    let file: SoundFile = serde_json::from_str(json).unwrap_or_else(|e| panic!("factory sound '{name}' is corrupt: {e}"));
                    factory.sounds.insert(name.to_string(), file);
                }
                _ => {}
            }
        }
        factory
    }
}
