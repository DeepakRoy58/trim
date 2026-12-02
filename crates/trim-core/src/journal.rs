//! undo journal. every action Trim takes is written here with one plain sentence.
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub ts: i64,
    pub kind: String,
    pub app: String,
    pub group_id: String,
    pub sentence: String,
    pub prev_cap: Option<u64>,
}

pub fn path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(format!(
        "{home}/.local/state/trim/journal.jsonl"
    )))
}

/// append one action entry. the file is kept small by trimming old lines.
pub fn record(kind: &str, app: &str, group_id: &str, sentence: &str, prev_cap: Option<u64>) {
    let Some(path) = path() else { return };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let entry = Entry {
        ts: Utc::now().timestamp(),
        kind: kind.to_string(),
        app: app.to_string(),
        group_id: group_id.to_string(),
        sentence: sentence.to_string(),
        prev_cap,
    };
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    let Ok(line) = serde_json::to_string(&entry) else {
        return;
    };
    let _ = writeln!(file, "{line}");
    let _ = file.sync_data();
    trim_file(&path);
}

/// keep the journal under 2000 entries.
fn trim_file(path: &PathBuf) {
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= 2000 {
        return;
    }
    let keep = &lines[lines.len() - 2000..];
    let _ = fs::write(path, keep.join("\n") + "\n");
}

/// read entries, newest first.
pub fn last(n: usize) -> Vec<Entry> {
    let Some(path) = path() else {
        return Vec::new();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    entries.reverse();
    entries.truncate(n);
    entries
}
