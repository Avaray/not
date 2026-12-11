use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FORMAT_VERSION: u32 = 1;
pub const FORMAT_MELODY: &str = "not-melody";
pub const FORMAT_SOUND: &str = "not-sound";
pub const FORMAT_PRESET: &str = "not-preset";
pub const FORMAT_BUNDLE: &str = "not-bundle";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigFile {
    pub version: u32,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub commands: BTreeMap<String, Command>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,
    #[serde(default = "default_max_queue")]
    pub max_queue: u32,
    #[serde(default = "default_max_queue_seconds")]
    pub max_queue_seconds: u32,
    #[serde(default = "default_idle_timeout_s")]
    pub idle_timeout_s: u64,
    #[serde(default)]
    pub lead_in_ms: u32,
    #[serde(default)]
    pub metronome: bool,
    #[serde(default = "default_true")]
    pub mouse: bool,
    #[serde(default = "default_keymap")]
    pub keymap: BTreeMap<String, Vec<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { master_volume: default_master_volume(), max_queue: default_max_queue(), max_queue_seconds: default_max_queue_seconds(), idle_timeout_s: default_idle_timeout_s(), lead_in_ms: 0, metronome: false, mouse: true, keymap: default_keymap() }
    }
}

fn default_master_volume() -> f32 {
    1.0
}

fn default_max_queue() -> u32 {
    10
}

fn default_max_queue_seconds() -> u32 {
    120
}

fn default_idle_timeout_s() -> u64 {
    5
}

fn default_true() -> bool {
    true
}

fn default_keymap() -> BTreeMap<String, Vec<String>> {
    BTreeMap::from([("3x4".to_string(), vec!["q".to_string(), "w".to_string(), "e".to_string(), "r".to_string(), "a".to_string(), "s".to_string(), "d".to_string(), "f".to_string(), "z".to_string(), "x".to_string(), "c".to_string(), "v".to_string()])])
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Command {
    pub melody: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repeat {
    #[serde(default = "default_repeat_count")]
    pub count: u32,
    #[serde(default)]
    pub gap_ms: u32,
}

impl Default for Repeat {
    fn default() -> Self {
        Self { count: default_repeat_count(), gap_ms: 0 }
    }
}

fn default_repeat_count() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MelodyFile {
    pub format: String,
    pub version: u32,
    #[serde(flatten)]
    pub body: MelodyBody,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NamedMelody {
    pub name: String,
    #[serde(flatten)]
    pub body: MelodyBody,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MelodyBody {
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_tempo")]
    pub tempo: u32,
    #[serde(default = "default_melody_volume")]
    pub volume: f32,
    #[serde(default)]
    pub repeat: Repeat,
    pub kit: Kit,
    #[serde(default)]
    pub events: Vec<Event>,
}

fn default_tempo() -> u32 {
    120
}

fn default_melody_volume() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kit {
    #[serde(default = "default_grid")]
    pub grid: [u32; 2],
    pub pads: Vec<Pad>,
}

fn default_grid() -> [u32; 2] {
    [3, 4]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pad {
    pub instrument: InstrumentId,
    pub note: u8,
    #[serde(default)]
    pub tweaks: Tweaks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tweaks {
    #[serde(default = "default_level")]
    pub level: u8,
    #[serde(default = "default_neutral")]
    pub brightness: u8,
    #[serde(default = "default_neutral")]
    pub decay: u8,
    #[serde(default = "default_neutral")]
    pub detune: u8,
    #[serde(default = "default_neutral")]
    pub grit: u8,
    #[serde(default = "default_neutral")]
    pub pan: u8,
    #[serde(default)]
    pub reso: u8,
}

impl Default for Tweaks {
    fn default() -> Self {
        Self { level: default_level(), brightness: default_neutral(), decay: default_neutral(), detune: default_neutral(), grit: default_neutral(), pan: default_neutral(), reso: 0 }
    }
}

fn default_level() -> u8 {
    100
}

fn default_neutral() -> u8 {
    50
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub start: u32,
    pub len: u32,
    pub pad: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstrumentId {
    Blip,
    Bell,
    Click,
    Kick,
    Hat,
    Chirp,
    Static,
    Glitch,
    Square,
    Triangle,
    Snare,
    Zap,
    FmBass,
    Brass,
    Squelch,
    Tick,
    Shimmer,
    Pulse,
    Robot,
    Riser,
    Lead,
    Growl,
    Dub,
    Crack,
}

impl InstrumentId {
    pub const ALL: [InstrumentId; 24] = [
        InstrumentId::Blip,
        InstrumentId::Bell,
        InstrumentId::Click,
        InstrumentId::Kick,
        InstrumentId::Hat,
        InstrumentId::Chirp,
        InstrumentId::Static,
        InstrumentId::Glitch,
        InstrumentId::Square,
        InstrumentId::Triangle,
        InstrumentId::Snare,
        InstrumentId::Zap,
        InstrumentId::FmBass,
        InstrumentId::Brass,
        InstrumentId::Squelch,
        InstrumentId::Tick,
        InstrumentId::Shimmer,
        InstrumentId::Pulse,
        InstrumentId::Robot,
        InstrumentId::Riser,
        InstrumentId::Lead,
        InstrumentId::Growl,
        InstrumentId::Dub,
        InstrumentId::Crack,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            InstrumentId::Blip => "blip",
            InstrumentId::Bell => "bell",
            InstrumentId::Click => "click",
            InstrumentId::Kick => "kick",
            InstrumentId::Hat => "hat",
            InstrumentId::Chirp => "chirp",
            InstrumentId::Static => "static",
            InstrumentId::Glitch => "glitch",
            InstrumentId::Square => "square",
            InstrumentId::Triangle => "triangle",
            InstrumentId::Snare => "snare",
            InstrumentId::Zap => "zap",
            InstrumentId::FmBass => "fmbass",
            InstrumentId::Brass => "brass",
            InstrumentId::Squelch => "squelch",
            InstrumentId::Tick => "tick",
            InstrumentId::Shimmer => "shimmer",
            InstrumentId::Pulse => "pulse",
            InstrumentId::Robot => "robot",
            InstrumentId::Riser => "riser",
            InstrumentId::Lead => "lead",
            InstrumentId::Growl => "growl",
            InstrumentId::Dub => "dub",
            InstrumentId::Crack => "crack",
        }
    }

    pub fn note_range(self) -> (u8, u8) {
        match self {
            InstrumentId::Blip => (60, 108),
            InstrumentId::Bell => (60, 108),
            InstrumentId::Click => (60, 96),
            InstrumentId::Kick => (24, 55),
            InstrumentId::Hat => (84, 117),
            InstrumentId::Chirp => (60, 108),
            InstrumentId::Static => (48, 96),
            InstrumentId::Glitch => (60, 108),
            InstrumentId::Square => (48, 108),
            InstrumentId::Triangle => (24, 72),
            InstrumentId::Snare => (36, 84),
            InstrumentId::Zap => (60, 108),
            InstrumentId::FmBass => (24, 60),
            InstrumentId::Brass => (48, 96),
            InstrumentId::Squelch => (48, 108),
            InstrumentId::Tick => (60, 108),
            InstrumentId::Shimmer => (60, 108),
            InstrumentId::Pulse => (48, 108),
            InstrumentId::Robot => (48, 96),
            InstrumentId::Riser => (60, 108),
            InstrumentId::Lead => (48, 108),
            InstrumentId::Growl => (24, 60),
            InstrumentId::Dub => (36, 84),
            InstrumentId::Crack => (36, 84),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundFile {
    pub format: String,
    pub version: u32,
    pub instrument: InstrumentId,
    pub note: u8,
    #[serde(default)]
    pub tweaks: Tweaks,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetFile {
    pub format: String,
    pub version: u32,
    #[serde(default = "default_grid")]
    pub grid: [u32; 2],
    pub pads: Vec<Pad>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleFile {
    pub format: String,
    pub version: u32,
    pub melodies: Vec<NamedMelody>,
}
