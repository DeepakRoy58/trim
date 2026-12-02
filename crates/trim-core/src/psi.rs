//! kernel pressure: reads some/full avg10 from /proc/pressure and cgroup.pressure.
use std::path::PathBuf;

fn parse_pressure(text: &str) -> (f64, f64) {
    // returns (some_avg10, full_avg10)
    let mut some = 0.0;
    let mut full = 0.0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("some avg10=") {
            some = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
        }
        if let Some(rest) = line.strip_prefix("full avg10=") {
            full = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
        }
    }
    (some, full)
}

fn user_cgroup() -> Option<PathBuf> {
    let out = std::process::Command::new("id").arg("-u").output().ok()?;
    let uid = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let path = PathBuf::from(format!(
        "/sys/fs/cgroup/user.slice/user-{uid}.slice/user.scope"
    ));
    if path.exists() {
        Some(path)
    } else {
        Some(path.parent().unwrap().to_path_buf())
    }
}

pub fn memory_pressure() -> Option<(f64, f64)> {
    let path = user_cgroup()?;
    let text = std::fs::read_to_string(path.join("memory.pressure")).ok()?;
    Some(parse_pressure(&text))
}

/// total memory stall time in seconds, read from the kernel pressure file.
pub fn stall_seconds() -> u64 {
    let text = std::fs::read_to_string("/proc/pressure/memory").unwrap_or_default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("total ") {
            let micros = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            return micros / 1_000_000;
        }
    }
    0
}
