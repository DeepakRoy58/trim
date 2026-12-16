//! trim-proto: api types and version (v1), shared by every front end.
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

/// A question the daemon asks the owner. Answered with {"cmd":"answer"}.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: u64,
    pub app: String,
    pub text: String,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum Req {
    Status,
    Apps,
    Plan,
    History {
        range: String,
        max_points: u32,
    },
    Limit {
        app: String,
        size_bytes: u64,
        duration: Option<String>,
    },
    Freeze {
        app: String,
    },
    Wake {
        app: String,
    },
    Close {
        app: String,
        force: bool,
    },
    Undo {
        id: Option<u64>,
    },
    Explain {
        id: u64,
    },
    Stalls {
        since: Option<String>,
    },
    Doctor {
        fix: bool,
        report: bool,
    },
    Pause {
        duration_s: Option<u64>,
    },
    Resume,
    SettingsGet,
    SettingsSet(serde_json::Value),
    Events,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
    pub pss_mb: u64,
    pub cpu: f64,
    pub memory: Vec<(String, u64)>,
    #[serde(default)]
    pub standby: u32,
    #[serde(default)]
    pub peak_mb: u64,
    pub typical_mb: u64,
    pub behavior: String,
    pub focused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    pub used_mb: u64,
    pub total_mb: u64,
    pub available_mb: u64,
    pub pressure: String,
    pub stall_s: u64,
    pub apps: Vec<AppInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActionInfo {
    pub id: u64,
    pub time: String,
    pub app: String,
    pub kind: String,
    pub reason: String,
    pub result: String,
    pub undone: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Res {
    pub ok: bool,
    pub data: Option<serde_json::Value>,
    pub error: Option<String>,
    pub action_id: Option<u64>,
}
