use crate::model::types::*;
use std::collections::BTreeMap;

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

    /// Stage 5: load embedded `assets/factory/{melodies,presets,sounds}/*.json`.
    pub fn embedded() -> Self {
        Self::empty()
    }
}
