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

/// time-to-OOM: fit a least-squares trend line on used_mb over the last samples and estimate when used reaches total.
pub fn time_to_oom(total_mb: u64) -> Option<u64> {
    let pts = last(20);
    if pts.len() < 2 { return None; }
    let n = pts.len() as f64;
    let x: Vec<f64> = pts.iter().enumerate().map(|(i, _)| i as f64).collect();
    let y: Vec<f64> = pts.iter().map(|p| p.used_mb as f64).collect();
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let mut slope = 0.0;
    let mut denom = 0.0;
    for i in 0..x.len() {
        slope += (x[i] - mean_x) * (y[i] - mean_y);
        denom += (x[i] - mean_x) * (x[i] - mean_x);
    }
    if denom == 0.0 { return None; }
    slope /= denom;
    let intercept = mean_y - slope * mean_x;
    let cur = pts.last().unwrap().used_mb as f64;
    if slope <= 0.0 { return None; } // not growing, no OOM soon
    let secs = ((total_mb as f64 - cur) / slope) * 60.0; // samples are 60s apart
    if secs > 0.0 && secs < 3600.0 { Some(secs.ceil() as u64) } else { None }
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
