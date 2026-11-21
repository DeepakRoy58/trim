// activity feed entries.
use serde::{Deserialize, Serialize};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub ts: i64,
    pub text: String,
}

impl Entry {
    pub fn new(text: String) -> Self { Self { ts: Utc::now().timestamp(), text } }
}
