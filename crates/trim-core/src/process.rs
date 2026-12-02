// process sampling and grouping into apps.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcInfo {
    pub pid: u32,
    pub ppid: u32,
    pub comm: String,
    pub exe: String,
    pub cgroup: String,
    pub rss_kb: u64,
    pub pss_kb: u64,
    pub approx: bool,
    pub cpu_jiffies: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppGroup {
    pub name: String,
    pub group_id: String,
    pub pids: Vec<u32>,
    pub pss_kb: u64,
    pub approx: bool,
    pub focused: bool,
    pub color: String,
    pub cpu_percent: f64,
    pub members: Vec<crate::model::MemberInfo>,
    pub protected: bool,
    pub cpu_weight: Option<u64>,
}

static PREV_JIFFIES: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<u32, u64>>> =
    std::sync::OnceLock::new();
static PSS_CACHE: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<u32, std::time::Instant>>,
> = std::sync::OnceLock::new();

const LAUNCHERS: &[&str] = &[
    "systemd",
    "(sd-pam)",
    "dbus-daemon",
    "dbus-broker",
    "dbus-broker-lau",
    "login",
    "greetd",
    "sddm",
    "sddm-helper",
    "gdm",
    "gdm-session-wor",
    "greetd",
    "sshd",
    "uwsm",
    "sudo",
    "su",
    "bash",
    "zsh",
    "fish",
    "sh",
    "dash",
    "nu",
    "tmux",
    "tmux: server",
    "tmux: client",
    "screen",
];
const COMPOSITORS: &[&str] = &[
    "Hyprland",
    "sway",
    "kwin_wayland",
    "gnome-shell",
    "river",
    "niri",
];
const TERMINALS: &[&str] = &[
    "kitty",
    "foot",
    "alacritty",
    "wezterm-gui",
    "konsole",
    "ghostty",
    "xterm",
    "gnome-terminal-",
    "kgx",
];

fn is_boundary(comm: &str) -> bool {
    LAUNCHERS.contains(&comm) || COMPOSITORS.contains(&comm) || TERMINALS.contains(&comm)
}

fn is_launcher(comm: &str) -> bool {
    LAUNCHERS.contains(&comm)
}

pub fn read_procs() -> HashMap<u32, ProcInfo> {
    let page_size = 4096u64; // typical
    let mut procs: Vec<ProcInfo> = Vec::new();
    let entries = match fs::read_dir("/proc") {
        Ok(e) => e,
        Err(_) => return HashMap::new(),
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let pid: u32 = match name.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };
        let stat = match fs::read_to_string(format!("/proc/{}/stat", pid)) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let (comm, rest) = parse_stat(&stat);
        let fields: Vec<&str> = rest.split_whitespace().collect();
        if fields.len() < 2 {
            continue;
        }
        let ppid: u32 = fields[1].parse().unwrap_or(0);
        let statm = fs::read_to_string(format!("/proc/{}/statm", pid)).unwrap_or_default();
        let statm_fields: Vec<&str> = statm.split_whitespace().collect();
        let rss_pages: u64 = statm_fields
            .get(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let rss_kb = rss_pages * page_size / 1024;
        if rss_kb == 0 {
            continue;
        }
        let exe = fs::read_link(format!("/proc/{}/exe", pid))
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let cgroup = fs::read_to_string(format!("/proc/{}/cgroup", pid)).unwrap_or_default();
        let cg = cgroup
            .lines()
            .last()
            .and_then(|l| l.split(':').nth(2))
            .unwrap_or("")
            .to_string();
        let utime: u64 = fields.get(11).and_then(|v| v.parse().ok()).unwrap_or(0);
        let stime: u64 = fields.get(12).and_then(|v| v.parse().ok()).unwrap_or(0);
        procs.push(ProcInfo {
            pid,
            ppid,
            comm,
            exe,
            cgroup: cg,
            rss_kb,
            pss_kb: rss_kb,
            approx: false,
            cpu_jiffies: utime + stime,
        });
    }

    // pss is expensive, so read it only for the top 40 by rss. the rest use rss
    // and are marked approximate, as the brief requires.
    let mut order: Vec<(u64, u32)> = procs.iter().map(|p| (p.rss_kb, p.pid)).collect();
    order.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    let mut top: std::collections::HashSet<u32> =
        order.iter().take(40).map(|&(_, pid)| pid).collect();
    // hysteresis: keep reading pss for pids read in the last 60s.
    if let Ok(cache) = PSS_CACHE
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
        .lock()
    {
        let now = std::time::Instant::now();
        for (pid, when) in cache.iter() {
            if now.duration_since(*when).as_secs() < 60 {
                top.insert(*pid);
            }
        }
    }
    // update cache: add newly read pids
    if let Ok(mut cache) = PSS_CACHE
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
        .lock()
    {
        let now = std::time::Instant::now();
        for pid in &top {
            cache.insert(*pid, now);
        }
        // prune old
        cache.retain(|_, when| now.duration_since(*when).as_secs() < 60);
    }

    // pss is slow, so only the top 40 by rss get it. serial is faster than
    // threads here because this machine has few cores and the reads are io bound.
    for p in procs.iter_mut() {
        if top.contains(&p.pid) {
            match read_pss_kb(p.pid) {
                Some(v) => p.pss_kb = v,
                None => p.approx = true,
            }
        } else {
            p.approx = true;
        }
    }
    procs.into_iter().map(|p| (p.pid, p)).collect()
}

fn read_pss_kb(pid: u32) -> Option<u64> {
    let content = fs::read_to_string(format!("/proc/{}/smaps_rollup", pid)).ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("Pss:") {
            return rest.split_whitespace().next()?.parse().ok();
        }
    }
    None
}

fn parse_stat(s: &str) -> (String, String) {
    let l = s.find('(').unwrap_or(0);
    let r = s.rfind(')').unwrap_or(s.len());
    let comm = s[l + 1..r].to_string();
    let rest = s[r + 2..].to_string();
    (comm, rest)
}

pub fn group_procs(
    procs: &HashMap<u32, ProcInfo>,
    focused_pid: Option<u32>,
) -> (Vec<AppGroup>, u64) {
    // build process tree, find group roots
    let mut sysmem: u64 = 0;
    // launcher memory goes to system
    for p in procs.values() {
        if is_launcher(&p.comm) {
            sysmem += p.pss_kb;
        }
    }

    // find root for each non-launcher process
    fn find_root(procs: &HashMap<u32, ProcInfo>, pid: u32) -> u32 {
        let mut cur = pid;
        let mut seen = std::collections::HashSet::new();
        seen.insert(cur);
        loop {
            let p = match procs.get(&cur) {
                Some(p) => p,
                None => return cur,
            };
            let parent = procs.get(&p.ppid);
            match parent {
                None => return cur,
                Some(par) => {
                    if is_boundary(&par.comm) || seen.contains(&par.pid) {
                        return cur;
                    }
                    cur = par.pid;
                    seen.insert(cur);
                }
            }
        }
    }

    let mut roots: HashMap<u32, Vec<u32>> = HashMap::new();
    for pid in procs.keys() {
        if let Some(p) = procs.get(pid) {
            if is_launcher(&p.comm) {
                continue;
            }
            let r = find_root(procs, *pid);
            roots.entry(r).or_default().push(*pid);
        }
    }

    // merge roots by unit or exe
    let mut parent: HashMap<u32, u32> = roots.keys().map(|&k| (k, k)).collect();
    fn find(parent: &mut HashMap<u32, u32>, x: u32) -> u32 {
        let mut cur = x;
        while parent.get(&cur).copied().unwrap_or(cur) != cur {
            let p = parent.get(&cur).copied().unwrap_or(cur);
            parent.insert(cur, parent.get(&p).copied().unwrap_or(p));
            cur = p;
        }
        cur
    }

    // blocked units (terminals/compositors own their unit)
    let mut blocked_units = std::collections::HashSet::new();
    for &k in roots.keys() {
        let p = &procs[&k];
        if TERMINALS.contains(&p.comm.as_str()) || COMPOSITORS.contains(&p.comm.as_str()) {
            // extract unit from cgroup
            if let Some(u) = extract_unit(&p.cgroup) {
                blocked_units.insert(u);
            }
        }
    }

    let mut by_unit: HashMap<String, u32> = HashMap::new();
    let mut by_exe: HashMap<String, u32> = HashMap::new();
    for &k in roots.keys() {
        let p = &procs[&k];
        if let Some(u) = extract_unit(&p.cgroup) {
            if !blocked_units.contains(&u) {
                if let Some(&existing) = by_unit.get(&u) {
                    let r1 = find(&mut parent, k);
                    let r2 = find(&mut parent, existing);
                    if r1 != r2 {
                        parent.insert(r1, r2);
                    }
                } else {
                    by_unit.insert(u, k);
                }
            }
        }
        if !p.exe.is_empty() {
            if let Some(&existing) = by_exe.get(&p.exe) {
                let r1 = find(&mut parent, k);
                let r2 = find(&mut parent, existing);
                if r1 != r2 {
                    parent.insert(r1, r2);
                }
            } else {
                by_exe.insert(p.exe.clone(), k);
            }
        }
    }

    // merge by display name
    let mut merged: HashMap<u32, Vec<u32>> = HashMap::new();
    for (&k, pids) in &roots {
        let r = find(&mut parent, k);
        merged.entry(r).or_default().extend(pids.clone());
    }

    // name resolution
    let desktop_names = read_desktop_names();
    let mut named: HashMap<String, Vec<u32>> = HashMap::new();
    for (&root_key, pids) in &merged {
        // name from the group root, not the biggest helper, so an app is not
        // renamed after a runtime it loads.
        let lead_pid = if procs.contains_key(&root_key) {
            root_key
        } else {
            *pids
                .iter()
                .max_by_key(|&&pid| procs.get(&pid).map(|p| p.pss_kb).unwrap_or(0))
                .unwrap()
        };
        let lead = &procs[&lead_pid];
        let name = resolve_name(lead, &desktop_names);
        named.entry(name).or_default().extend(pids.clone());
    }

    // build app groups
    let colors = [
        "#e59c4a", "#d9788b", "#7cc49a", "#c3cf6a", "#d6b68d", "#e5815a", "#a8a560", "#c4675a",
        "#e5b86a",
    ];
    let mut taken_colors: Vec<usize> = Vec::new();
    let mut apps: Vec<AppGroup> = Vec::new();
    // sort by pss desc, focused first
    let mut named_vec: Vec<(String, Vec<u32>)> = named.into_iter().collect();
    named_vec.sort_by(|a, b| {
        let pa: u64 =
            a.1.iter()
                .map(|pid| procs.get(pid).map(|p| p.pss_kb).unwrap_or(0))
                .sum();
        let pb: u64 =
            b.1.iter()
                .map(|pid| procs.get(pid).map(|p| p.pss_kb).unwrap_or(0))
                .sum();
        pb.cmp(&pa)
    });

    // per process cpu from jiffies deltas. percentages are relative to all cpus
    // so the app bands stack to at most 100 percent.
    let mut deltas: HashMap<u32, u64> = HashMap::new();
    let mut total_delta: u64 = 0;
    if let Ok(mut prev) = PREV_JIFFIES
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
        .lock()
    {
        for p in procs.values() {
            let d = p
                .cpu_jiffies
                .saturating_sub(prev.get(&p.pid).copied().unwrap_or(p.cpu_jiffies));
            deltas.insert(p.pid, d);
            total_delta += d;
        }
        *prev = procs.iter().map(|(k, p)| (*k, p.cpu_jiffies)).collect();
    }

    for (name, pids) in &named_vec {
        let pss: u64 = pids
            .iter()
            .map(|pid| procs.get(pid).map(|p| p.pss_kb).unwrap_or(0))
            .sum();
        let approx = pids
            .iter()
            .any(|pid| procs.get(pid).map(|p| p.approx).unwrap_or(false));
        let focused = focused_pid.map_or(false, |fp| pids.contains(&fp));
        let group_delta: u64 = pids
            .iter()
            .map(|pid| deltas.get(pid).copied().unwrap_or(0))
            .sum();
        let cpu_percent = if total_delta > 0 {
            group_delta as f64 / total_delta as f64 * 100.0
        } else {
            0.0
        };
        let mut members: Vec<crate::model::MemberInfo> = pids
            .iter()
            .map(|pid| {
                let p = &procs[pid];
                let d = deltas.get(pid).copied().unwrap_or(0);
                let mcpu = if total_delta > 0 {
                    d as f64 / total_delta as f64 * 100.0
                } else {
                    0.0
                };
                crate::model::MemberInfo {
                    pid: *pid,
                    name: p.comm.clone(),
                    pss_kb: p.pss_kb,
                    cpu_percent: mcpu,
                }
            })
            .collect();
        members.sort_by(|a, b| b.pss_kb.cmp(&a.pss_kb));
        let protected = focused
            || pids.iter().any(|pid| {
                let c = &procs[pid].comm;
                COMPOSITORS.contains(&c.as_str())
                    || c == "pipewire"
                    || c == "trim-gui"
                    || c == "trimd"
            });
        let color = if focused {
            "#f2f2f3".to_string()
        } else {
            let h = hash_str(name);
            let mut idx = (h as usize) % colors.len();
            let mut tries = 0;
            // only 9 colors exist, so stop searching once all are taken.
            while taken_colors.contains(&idx) && tries < colors.len() {
                idx = (idx + 1) % colors.len();
                tries += 1;
            }
            if !taken_colors.contains(&idx) {
                taken_colors.push(idx);
            }
            colors[idx].to_string()
        };
        apps.push(AppGroup {
            name: name.clone(),
            group_id: name.clone(),
            pids: pids.clone(),
            pss_kb: pss,
            approx,
            focused,
            color,
            cpu_percent,
            members,
            protected,
            cpu_weight: None,
        });
    }

    // system = used - sum of all groups + launcher memory
    let total_kb = 0; // placeholder, caller computes
    let _ = total_kb;

    (apps, sysmem)
}

fn extract_unit(cg: &str) -> Option<String> {
    // find app-*.scope or app-*.service
    for part in cg.split('/') {
        if part.starts_with("app-") && (part.ends_with(".scope") || part.ends_with(".service")) {
            return Some(part.to_string());
        }
    }
    None
}

fn read_desktop_names() -> HashMap<String, String> {
    let mut names = HashMap::new();
    let dirs = vec![
        "/usr/share/applications".to_string(),
        format!(
            "{}/.local/share/applications",
            std::env::var("HOME").unwrap_or_default()
        ),
        "/var/lib/flatpak/exports/share/applications".to_string(),
    ];
    for d in &dirs {
        if let Ok(entries) = fs::read_dir(d) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                    if let Ok(content) = fs::read_to_string(&path) {
                        let mut name = None;
                        let mut exe = None;
                        let mut wm = None;
                        for line in content.lines() {
                            if line.starts_with('[') && line != "[Desktop Entry]" {
                                break;
                            }
                            if line.starts_with("Name=") && name.is_none() {
                                name = Some(line[5..].to_string());
                            } else if line.starts_with("Exec=") && exe.is_none() {
                                exe = Some(line[5..].to_string());
                            } else if line.starts_with("StartupWMClass=") {
                                wm = Some(line[15..].to_string());
                            }
                        }
                        if let Some(n) = name {
                            if let Some(e) = &exe {
                                let toks: Vec<&str> = e
                                    .split_whitespace()
                                    .filter(|t| {
                                        *t != "env" && !t.contains('=') && !t.starts_with('%')
                                    })
                                    .collect();
                                if !toks.is_empty() {
                                    let key = std::path::Path::new(toks[0])
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_lowercase();
                                    names.entry(key).or_insert_with(|| n.clone());
                                }
                            }
                            if let Some(w) = &wm {
                                names.entry(w.to_lowercase()).or_insert_with(|| n.clone());
                            }
                        }
                    }
                }
            }
        }
    }
    names
}

fn resolve_name(p: &ProcInfo, desk: &HashMap<String, String>) -> String {
    if p.comm == "trim-gui" || p.comm == "trim" || p.exe.contains("trim-gui") {
        return "Trim".into();
    }
    // a. desktop file
    let exe_base = std::path::Path::new(&p.exe)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if let Some(name) = desk.get(&exe_base) {
        return name.clone();
    }
    if let Some(name) = desk.get(&p.comm.to_lowercase()) {
        return name.clone();
    }
    // b. hyprland client class - handled by caller if needed
    // c. /opt or /usr/lib path
    let re = regex_lite(&p.exe);
    if let Some(dir) = re {
        let d = dir
            .trim_end_matches("-bin")
            .trim_end_matches("-git")
            .replace('-', " ")
            .replace('_', " ");
        // capitalize
        return d
            .split_whitespace()
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().to_string() + &c.as_str().to_lowercase(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    // d. exe basename
    if !p.exe.is_empty() {
        let base = std::path::Path::new(&p.exe)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        return base;
    }
    p.comm.clone()
}

fn regex_lite(path: &str) -> Option<String> {
    // match /opt/{dir}/ or /usr/lib/{dir}/ or /usr/lib64/{dir}/
    for prefix in &["/opt/", "/usr/lib/", "/usr/lib64/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            if let Some(slash) = rest.find('/') {
                return Some(rest[..slash].to_string());
            }
        }
    }
    None
}

fn hash_str(s: &str) -> u32 {
    let mut h: u32 = 0;
    for c in s.bytes() {
        h = h.wrapping_mul(31).wrapping_add(c as u32);
    }
    h
}

pub fn get_focused_pid() -> Option<u32> {
    // hyprctl activewindow -j
    let output = std::process::Command::new("hyprctl")
        .args(["activewindow", "-j"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    // parse pid from json
    // simple: find "pid": number
    if let Some(idx) = text.find("\"pid\":") {
        let rest = text[idx + 6..].trim_start();
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(pid) = num.parse::<u32>() {
            if pid > 0 {
                return Some(pid);
            }
        }
    }
    None
}

pub fn read_cpu_temp() -> Option<f64> {
    // x86_pkg_temp first
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for e in entries.flatten() {
            let zone = e.path();
            let typ = fs::read_to_string(zone.join("type")).unwrap_or_default();
            if typ.trim() == "x86_pkg_temp" {
                if let Ok(s) = fs::read_to_string(zone.join("temp")) {
                    if let Ok(v) = s.trim().parse::<i64>() {
                        let t = v as f64 / 1000.0;
                        if t >= 10.0 && t <= 120.0 {
                            return Some(t);
                        }
                    }
                }
            }
        }
    }
    // coretemp Package id 0
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for e in entries.flatten() {
            let hwmon = e.path();
            let name = fs::read_to_string(hwmon.join("name")).unwrap_or_default();
            if name.trim() == "coretemp" {
                for i in 1..=10 {
                    let label = fs::read_to_string(hwmon.join(format!("temp{}_label", i)))
                        .unwrap_or_default();
                    if label.trim() == "Package id 0" {
                        if let Ok(s) = fs::read_to_string(hwmon.join(format!("temp{}_input", i))) {
                            if let Ok(v) = s.trim().parse::<i64>() {
                                let t = v as f64 / 1000.0;
                                if t >= 10.0 && t <= 120.0 {
                                    return Some(t);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
