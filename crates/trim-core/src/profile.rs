// profile loading from ~/.config/trim/profiles.
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub caps: std::collections::HashMap<String, u64>,
}

pub fn load(name: &str) -> Option<Profile> {
    let home = std::env::var("HOME").ok()?;
    let p = format!("{}/.config/trim/profiles/{}.toml", home, name);
    let raw = fs::read_to_string(p).ok()?;
    toml::from_str(&raw).ok()
}

pub fn list() -> Vec<String> {
    let home = match std::env::var("HOME") {
        Ok(h) => h,
        _ => return vec![],
    };
    let dir = format!("{}/.config/trim/profiles", home);
    let mut out = vec![];
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if let Some(n) = e.path().file_stem().and_then(|s| s.to_str()) {
                out.push(n.to_string());
            }
        }
    }
    out
}
