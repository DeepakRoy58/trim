//! black box: ring buffer of samples, written every second with fsync.
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

const MAX: usize = 3600; // 1/s for 1 hour
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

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
    Some(PathBuf::from(format!(
        "{home}/.local/state/trim/blackbox.jsonl"
    )))
}

pub fn push(s: Sample) {
    let Some(p) = path() else { return };
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut f = match OpenOptions::new().create(true).append(true).open(&p) {
        Ok(f) => f,
        Err(_) => return,
    };
    let _ = writeln!(f, "{}", serde_json::to_string(&s).unwrap_or_default());
    let _ = f.sync_data();
    if f.metadata()
        .map(|m| m.len() > MAX_FILE_BYTES)
        .unwrap_or(false)
    {
        trim_file(&p);
    }
}

// keep the file small by dropping the oldest lines.
fn trim_file(path: &PathBuf) {
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= MAX {
        return;
    }
    let keep = &lines[lines.len() - MAX..];
    let _ = fs::write(path, keep.join("\n") + "\n");
}

pub fn last(n: usize) -> Vec<Sample> {
    let p = match path() {
        Some(p) => p,
        None => return vec![],
    };
    let t = fs::read_to_string(&p).ok().unwrap_or_default();
    let mut v: Vec<Sample> = t
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    while v.len() > MAX {
        v.remove(0);
    }
    v.into_iter()
        .rev()
        .take(n)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

/// time to run out of memory, in seconds, from the real sample timestamps.
/// returns None when memory is not growing or the history is too short.
pub fn time_to_oom(total_mb: u64) -> Option<u64> {
    let pts = last(20);
    if pts.len() < 2 {
        return None;
    }
    let t0 = pts[0].ts;
    let x: Vec<f64> = pts.iter().map(|p| (p.ts - t0) as f64 / 1000.0).collect();
    let y: Vec<f64> = pts.iter().map(|p| p.used_mb as f64).collect();
    let n = pts.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let mut num = 0.0;
    let mut den = 0.0;
    for i in 0..x.len() {
        num += (x[i] - mean_x) * (y[i] - mean_y);
        den += (x[i] - mean_x) * (x[i] - mean_x);
    }
    if den == 0.0 {
        return None;
    }
    let slope = num / den; // MiB per second
    if slope <= 0.0 {
        return None;
    }
    let cur = pts[pts.len() - 1].used_mb as f64;
    let secs = (total_mb as f64 - cur) / slope;
    if secs > 0.0 && secs < 3600.0 {
        Some(secs.ceil() as u64)
    } else {
        None
    }
}

pub fn classify() -> Option<&'static str> {
    let pts = last(10);
    if let Some(l) = pts.last() {
        if l.temp_c > 90.0 {
            return Some("Thermal (temperature above 90 degrees)");
        }
        if l.oom {
            return Some("Memory (OOM)");
        }
    }
    if pts.len() >= 2 && pts[0].temp_c > 85.0 {
        return Some("Thermal (temperature above 85 degrees)");
    }
    Some("Memory (pressure)")
}
