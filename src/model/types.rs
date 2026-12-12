use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FORMAT_VERSION: u32 = 2;
pub const FORMAT_MELODY: &str = "not-melody";
pub const FORMAT_SOUND: &str = "not-sound";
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
}

impl Default for Settings {
    fn default() -> Self {
        Self { master_volume: default_master_volume(), max_queue: default_max_queue(), max_queue_seconds: default_max_queue_seconds(), idle_timeout_s: default_idle_timeout_s(), lead_in_ms: 0 }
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

/// Per-track display metadata, positional like step mutes/octaves:
/// decompile sorts voices by first note, so heavy edits can shift tracks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TrackMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Index into the studio track palette; None follows the instrument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u8>,
}

fn track_meta_is_default(meta: &[TrackMeta; crate::model::pattern::TRACK_COUNT]) -> bool {
    meta.iter().all(|m| m.label.is_none() && m.color.is_none())
}

/// Old files may carry the 4-slot array; pad (or trim) to the live size.
fn deserialize_track_meta<'de, D>(deserializer: D) -> Result<[TrackMeta; crate::model::pattern::TRACK_COUNT], D::Error>
where
    D: serde::Deserializer<'de>,
{
    let list = Vec::<TrackMeta>::deserialize(deserializer)?;
    let mut out: [TrackMeta; crate::model::pattern::TRACK_COUNT] = std::array::from_fn(|_| TrackMeta::default());
    for (slot, meta) in out.iter_mut().zip(list) {
        *slot = meta;
    }
    Ok(out)
}

fn is_zero(value: &usize) -> bool {
    *value == 0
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
    #[serde(default, skip_serializing_if = "track_meta_is_default", deserialize_with = "deserialize_track_meta")]
    pub track_meta: [TrackMeta; crate::model::pattern::TRACK_COUNT],
    /// Visible step-grid tracks saved with the melody; 0 (or missing) means
    /// auto-fit to used tracks. The editor always saves at least 1.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tracks_shown: usize,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pad {
    pub instrument: InstrumentId,
    pub note: u8,
    #[serde(default)]
    pub tweaks: Tweaks,
    /// Full custom voice (format v2). When None, the pad renders the baked-in
    /// instrument params. Tweaks apply on top either way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<crate::engine::LayeredVoice>,
    /// Source sound name (display only; the voice is a copy, not a reference).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<crate::engine::LayeredVoice>,
    /// Free-form tuning notes (JSON has no comments).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleFile {
    pub format: String,
    pub version: u32,
    pub melodies: Vec<NamedMelody>,
}
