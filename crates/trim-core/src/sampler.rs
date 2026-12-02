// read /proc and sysfs. no allocations beyond needed.
use crate::actions;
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
                        if (10.0..=120.0).contains(&t) {
                            return Some(t);
                        }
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
                                if (10.0..=120.0).contains(&t) {
                                    return Some(t);
                                }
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
                        if (10.0..=120.0).contains(&t) {
                            return Some(t);
                        }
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
                        if (10.0..=120.0).contains(&t) {
                            return Some(t);
                        }
                    }
                }
            }
        }
    }
    None
}

static PREV_CPU: std::sync::Mutex<Option<(u64, u64)>> = std::sync::Mutex::new(None);

pub fn read_cpu_usage() -> f64 {
    // real usage from /proc/stat deltas, not load average.
    let stat = match fs::read_to_string("/proc/stat") {
        Ok(s) => s,
        Err(_) => return 0.0,
    };
    let line = match stat.lines().next() {
        Some(l) => l,
        None => return 0.0,
    };
    let vals: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if vals.len() < 4 {
        return 0.0;
    }
    let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
    let total: u64 = vals.iter().take(8).sum();
    let mut prev = match PREV_CPU.lock() {
        Ok(p) => p,
        Err(_) => return 0.0,
    };
    let usage = match *prev {
        Some((pi, pt)) if total > pt => {
            let dt = (total - pt) as f64;
            let di = idle.saturating_sub(pi) as f64;
            ((dt - di) / dt * 100.0).clamp(0.0, 100.0)
        }
        _ => 0.0,
    };
    *prev = Some((idle, total));
    usage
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
    let mut app_groups: Vec<crate::model::AppGroup> = groups
        .iter()
        .map(|g| crate::model::AppGroup {
            name: g.name.clone(),
            group_id: g.group_id.clone(),
            pids: g.pids.clone(),
            pss_kb: g.pss_kb,
            approx: g.approx,
            focused: g.focused,
            color: g.color.clone(),
            pid_count: g.pids.len() as u32,
            cpu_percent: g.cpu_percent,
            members: g.members.clone(),
            cap_bytes: None,
            frozen: false,
            protected: g.protected,
            cpu_weight: None,
        })
        .collect();
    // reflect limits and freezes from persisted state into the groups
    actions::apply_action_state(&mut app_groups);

    let (core_temps, core_labels) = read_core_temps();
    Sample {
        ts_ms: chrono::Utc::now().timestamp_millis(),
        mem,
        pressure,
        cpu,
        processes: Vec::new(),
        app_groups,
        sysmem_kb: sysmem,
        focused_pid: focused,
        core_temps,
        core_labels,
    }
}

// per core temps from hwmon. falls back to an empty list if the sensors are
// not readable, so the chart shows only the package line then.
pub fn read_core_temps() -> (Vec<f64>, Vec<String>) {
    let mut temps = Vec::new();
    let mut labels = Vec::new();
    let entries = match fs::read_dir("/sys/class/hwmon") {
        Ok(e) => e,
        Err(_) => return (temps, labels),
    };
    for entry in entries.flatten() {
        let hwmon = entry.path();
        let name = fs::read_to_string(hwmon.join("name"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if name != "coretemp" && name != "k10temp" && name != "zenpower" {
            continue;
        }
        let mut idx = 0;
        while let Ok(label) = fs::read_to_string(hwmon.join(format!("temp{}_label", idx + 1))) {
            let label = label.trim().to_string();
            if let Ok(raw) = fs::read_to_string(hwmon.join(format!("temp{}_input", idx + 1))) {
                if let Ok(v) = raw.trim().parse::<f64>() {
                    let t = v / 1000.0;
                    if (10.0..=120.0).contains(&t) {
                        labels.push(label);
                        temps.push(t);
                    }
                }
            }
            idx += 1;
            if idx > 32 {
                break;
            }
        }
    }
    (temps, labels)
}
