// read /proc and sysfs. no allocations beyond needed.
use crate::model::{CpuInfo, MemoryInfo, Pressure, Sample};
use crate::process;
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
    for tok in line.split_whitespace() {
        if let Some(v) = tok.strip_prefix("avg10=") {
            return v.parse().unwrap_or(0.0);
        }
    }
    0.0
}

pub fn read_cpu_temp() -> Option<f64> {
    // probe order: x86_pkg_temp, then coretemp (Package id 0), then k10temp, then acpitz
    // 1. thermal zones with type x86_pkg_temp
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for e in entries.flatten() {
            let zone = e.path();
            let typ = fs::read_to_string(zone.join("type")).unwrap_or_default();
            if typ.trim() == "x86_pkg_temp" {
                if let Ok(s) = fs::read_to_string(zone.join("temp")) {
                    if let Ok(v) = s.trim().parse::<i64>() {
                        let t = v as f64 / 1000.0;
                        if t >= 10.0 && t <= 120.0 { return Some(t); }
                    }
                }
            }
        }
    }
    // 2. hwmon coretemp (Package id 0)
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for e in entries.flatten() {
            let hwmon = e.path();
            let name = fs::read_to_string(hwmon.join("name")).unwrap_or_default();
            if name.trim() == "coretemp" {
                // find the temp input whose label is "Package id 0"
                for i in 1..=10 {
                    let label_path = hwmon.join(format!("temp{}_label", i));
                    let label = fs::read_to_string(&label_path).unwrap_or_default();
                    if label.trim() == "Package id 0" {
                        if let Ok(s) = fs::read_to_string(hwmon.join(format!("temp{}_input", i))) {
                            if let Ok(v) = s.trim().parse::<i64>() {
                                let t = v as f64 / 1000.0;
                                if t >= 10.0 && t <= 120.0 { return Some(t); }
                            }
                        }
                    }
                }
            }
        }
    }
    // 3. k10temp
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for e in entries.flatten() {
            let hwmon = e.path();
            let name = fs::read_to_string(hwmon.join("name")).unwrap_or_default();
            if name.trim() == "k10temp" {
                if let Ok(s) = fs::read_to_string(hwmon.join("temp1_input")) {
                    if let Ok(v) = s.trim().parse::<i64>() {
                        let t = v as f64 / 1000.0;
                        if t >= 10.0 && t <= 120.0 { return Some(t); }
                    }
                }
            }
        }
    }
    // 4. acpitz
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for e in entries.flatten() {
            let zone = e.path();
            let typ = fs::read_to_string(zone.join("type")).unwrap_or_default();
            if typ.trim() == "acpitz" {
                if let Ok(s) = fs::read_to_string(zone.join("temp")) {
                    if let Ok(v) = s.trim().parse::<i64>() {
                        let t = v as f64 / 1000.0;
                        if t >= 10.0 && t <= 120.0 { return Some(t); }
                    }
                }
            }
        }
    }
    None
}

pub fn read_cpu_usage() -> f64 {
    if let Ok(s) = fs::read_to_string("/proc/loadavg") {
        let first: f64 = s.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
        return (first / 4.0 * 100.0).min(100.0);
    }
    0.0
}

pub fn sample() -> Sample {
    let mem = read_meminfo().unwrap_or(MemoryInfo {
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
    let procs = process::read_procs();
    let focused = process::get_focused_pid();
    let (groups, sysmem) = process::group_procs(&procs, focused);
    let app_groups: Vec<crate::model::AppGroup> = groups.iter().map(|g| crate::model::AppGroup {
        name: g.name.clone(),
        pss_kb: g.pss_kb,
        approx: g.approx,
        focused: g.focused,
        color: g.color.clone(),
        pid_count: g.pids.len() as u32,
    }).collect();
    Sample {
        ts_ms: chrono::Utc::now().timestamp_millis(),
        mem,
        pressure,
        cpu,
        processes: Vec::new(),
        app_groups,
        sysmem_kb: sysmem,
        focused_pid: focused,
    }
}
