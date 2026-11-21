// read /proc and sysfs. no allocations beyond needed.
use crate::model::{CpuInfo, MemoryInfo, Pressure, Sample};
use anyhow::Result;
use std::fs;

pub fn read_meminfo() -> Result<MemoryInfo> {
    let raw = fs::read_to_string("/proc/meminfo")?;
    let mut total = 0u64;
    let mut avail = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or("");
        let val: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        match key {
            "MemTotal:" => total = val,
            "MemAvailable:" => avail = val,
            "SwapTotal:" => swap_total = val,
            "SwapFree:" => swap_free = val,
            _ => {}
        }
    }
    Ok(MemoryInfo {
        total_kb: total,
        available_kb: avail,
        swap_total_kb: swap_total,
        swap_free_kb: swap_free,
    })
}

pub fn read_pressure() -> Pressure {
    // /proc/pressure/memory
    let mut some = 0.0;
    let mut full = 0.0;
    if let Ok(raw) = fs::read_to_string("/proc/pressure/memory") {
        for line in raw.lines() {
            if line.starts_with("some") {
                some = parse_psi_avg10(line);
            } else if line.starts_with("full") {
                full = parse_psi_avg10(line);
            }
        }
    }
    Pressure {
        some_avg10: some,
        full_avg10: full,
    }
}

fn parse_psi_avg10(line: &str) -> f64 {
    // "some avg10=0.00 avg60=0.00 avg300=0.00 total=0"
    for tok in line.split_whitespace() {
        if let Some(v) = tok.strip_prefix("avg10=") {
            return v.parse().unwrap_or(0.0);
        }
    }
    0.0
}

pub fn read_cpu_temp() -> Option<f64> {
    // first thermal zone
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for e in entries.flatten() {
            let p = e.path().join("temp");
            if let Ok(s) = fs::read_to_string(&p) {
                if let Ok(v) = s.trim().parse::<i64>() {
                    return Some(v as f64 / 1000.0);
                }
            }
        }
    }
    None
}

pub fn read_cpu_usage() -> f64 {
    // simple: read /proc/stat first line, compute not tracked; return 0 placeholder delta.
    // real delta handled by daemon over time. here return instantaneous-ish via loadavg.
    if let Ok(s) = fs::read_to_string("/proc/loadavg") {
        let first: f64 = s.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
        return (first / 4.0 * 100.0).min(100.0);
    }
    0.0
}

pub fn sample() -> Sample {
    use crate::model::Sample;
    let mem = read_meminfo().unwrap_or(crate::model::MemoryInfo {
        total_kb: 0,
        available_kb: 0,
        swap_total_kb: 0,
        swap_free_kb: 0,
    });
    let pressure = read_pressure();
    let temp = read_cpu_temp();
    let cpu = CpuInfo {
        usage_percent: read_cpu_usage(),
        temp_c: temp,
    };
    Sample {
        ts_ms: chrono::Utc::now().timestamp_millis(),
        mem,
        pressure,
        cpu,
        processes: Vec::new(),
    }
}
