// black box: ring buffer of samples, shutdown classification.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Sample {
    pub ts: i64,
    pub used_mb: u64,
    pub pressure_high: bool,
    pub temp_c: f64,
    pub top_names: Vec<String>,
    pub stall_s: u64,
}

pub fn path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(format!("{home}/.local/state/trim/blackbox.json")))
}

pub fn push(s: Sample) {
    let Some(p) = path() else { return };
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    let mut buf: Vec<Sample> = fs::read_to_string(&p).ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    buf.push(s);
    if buf.len() > 600 { buf.remove(0); }
    let _ = fs::write(&p, serde_json::to_string(&buf).unwrap_or_default());
}

pub fn last(n: usize) -> Vec<Sample> {
    let p = match path() { Some(p) => p, None => return vec![] };
    let t = fs::read_to_string(&p).ok().unwrap_or_default();
    let mut v: Vec<Sample> = serde_json::from_str(&t).unwrap_or_default();
    while v.len() > 600 { v.remove(0); }
    v.into_iter().rev().take(n).collect::<Vec<_>>().into_iter().rev().collect()
}

pub fn classify() -> Option<&'static str> {
    // thermal: high temp or frequency collapse, else memory, else unknown
    let pts = last(10);
    if let Some(l) = pts.last() {
        if l.temp_c > 90.0 { return Some("Thermal (temperature above 90 degrees)"); }
    }
    if pts.len() >= 2 && pts[0].temp_c > 0.0 && pts[pts.len() - 1].temp_c > 0.0 && pts[0].temp_c > 85.0 {
        return Some("Thermal (temperature above 85 degrees)");
    }
    Some("Memory (pressure or OOM)")
}
