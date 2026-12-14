// trim-ui-dev: dev-only replay crate. feeds recorded traces into the window for deterministic tests.
// Not part of any release build.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

pub struct TracePlayer {
    samples: Vec<Value>,
    index: usize,
}

impl TracePlayer {
    pub fn new(path: &str) -> Result<Self, String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let samples: Vec<Value> = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(Self { samples, index: 0 })
    }

    pub fn next_sample(&mut self) -> Option<Value> {
        if self.index >= self.samples.len() {
            return None;
        }
        let sample = self.samples[self.index].clone();
        self.index += 1;
        Some(sample)
    }

    pub fn reset(&mut self) {
        self.index = 0;
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub fn position(&self) -> usize {
        self.index
    }

    pub fn progress(&self) -> f32 {
        if self.samples.is_empty() {
            0.0
        } else {
            self.index as f32 / self.samples.len() as f32
        }
    }
}

/// Load a trace from the default test traces directory
pub fn load_trace(name: &str) -> Result<TracePlayer, String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    let path = PathBuf::from(home)
        .join(".local/share/trim/traces")
        .join(name);
    TracePlayer::new(path.to_str().unwrap_or(""))
}
