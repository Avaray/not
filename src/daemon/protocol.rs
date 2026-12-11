use serde::{Deserialize, Serialize};

pub const PROTO_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub proto: u32,
    #[serde(flatten)]
    pub body: RequestBody,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "lowercase")]
pub enum RequestBody {
    Ping,
    Play {
        name: String,
        #[serde(default)]
        repeat: Option<u32>,
        #[serde(default)]
        gap_ms: Option<u32>,
        #[serde(default)]
        volume: Option<f32>,
        #[serde(default)]
        wait: bool,
    },
    Stop,
    Shutdown,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl Response {
    pub fn ok() -> Self {
        Self { ok: true, error: None, message: None, available: None, version: None }
    }

    pub fn version() -> Self {
        Self { ok: true, error: None, message: None, available: None, version: Some(env!("CARGO_PKG_VERSION").to_string()) }
    }

    pub fn err(error: &str, message: String, available: Option<Vec<String>>) -> Self {
        Self { ok: false, error: Some(error.to_string()), message: Some(message), available, version: None }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FinishedEvent {
    pub event: String,
    pub id: u64,
}

impl FinishedEvent {
    pub fn new(id: u64) -> Self {
        Self { event: "finished".to_string(), id }
    }
}
