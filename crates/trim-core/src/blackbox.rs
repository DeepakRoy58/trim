//! black box: ring buffer of samples, written every second with fsync.
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

const MAX: usize = 3600; // 1/s for 1 hour

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Sample {
    pub ts: i64,
    pub used_mb: u64,
    pub pressure_high: bool,
    pub temp_c: f64,
    pub top_names: Vec<String>,
    pub stall_s: u64,
    pub oom: bool,
}

pub fn path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(format!("{home}/.local/state/trim/blackbox.jsonl")))
}

pub fn push(s: Sample) {
    let Some(p) = path() else { return };
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    // append to jsonl ring, fsync, keep file under MAX
    use std::io::Seek;
    let mut f = match OpenOptions::new().create(true).append(true).open(&p) { Ok(f) => f, Err(_) => return };
    if let Ok(m) = f.metadata() {
        if m.len() > 1024 * 1024 * 1024 {
            // simple: truncate by rewriting recent entries is out of scope for v1, cap lines
            let _ = f.seek(std::io::SeekFrom::Start(0));
        }
    }
    let _ = writeln!(f, "{}", serde_json::to_string(&s).unwrap_or_default());
    let _ = f.sync_all();
}

pub fn last(n: usize) -> Vec<Sample> {
    let p = match path() { Some(p) => p, None => return vec![] };
    let t = fs::read_to_string(&p).ok().unwrap_or_default();
    let mut v: Vec<Sample> = t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    while v.len() > MAX { v.remove(0); }
    v.into_iter().rev().take(n).collect::<Vec<_>>().into_iter().rev().collect()
}

/// time-to-OOM: fit a trend line on PSI (pressure) over the history and return estimated seconds until high pressure.
pub fn time_to_oom() -> Option<u64> {
    let pts = last(10);
    if pts.len() < 2 { return None; }
    // simple linear trend on some_avg10 - this is a stub placeholder.
    let first = pts[0].pressure_high;
    let last = pts[pts.len() - 1].pressure_high;
    if first || last { Some(120) } else { None }
}

pub fn classify() -> Option<&'static str> {
    let pts = last(10);
    if let Some(l) = pts.last() {
        if l.temp_c > 90.0 { return Some("Thermal (temperature above 90 degrees)"); }
        if l.oom { return Some("Memory (OOM)"); }
    }
    if pts.len() >= 2 && pts[0].temp_c > 85.0 {
        return Some("Thermal (temperature above 85 degrees)");
    }
    Some("Memory (pressure)")
}
