// real actions on cgroup v2. limits use memory.high, never memory.max, so an
// app is throttled instead of killed. freeze uses cgroup.freeze.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::AppGroup;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActionState {
    pub limits: Vec<Limit>,
    pub frozen: Vec<Freeze>,
    pub cpu_priorities: Vec<CpuPriority>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Limit {
    pub group_id: String,
    pub name: String,
    pub cap_bytes: u64,
    pub scope: String,
    pub originals: Vec<(u32, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Freeze {
    pub group_id: String,
    pub name: String,
    pub scope: String,
    pub owned_scope: bool,
    pub originals: Vec<(u32, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuPriority {
    pub group_id: String,
    pub name: String,
    pub scope: String,
    pub weight: u64,
    pub originals: Vec<(u32, String)>,
}

fn state_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(format!("{home}/.local/state/trim/actions.json"))
}

pub fn load() -> ActionState {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(state: &ActionState) {
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(state) {
        let _ = fs::write(path, json);
    }
}

fn user_service() -> Option<PathBuf> {
    let uid = std::process::Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let root = Path::new("/sys/fs/cgroup/user.slice");
    let entries = fs::read_dir(root).ok()?;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("user-") || !name.ends_with(".slice") {
            continue;
        }
        let inner = fs::read_dir(e.path()).ok()?;
        for e2 in inner.flatten() {
            let n2 = e2.file_name().to_string_lossy().to_string();
            if n2.ends_with(".service")
                && (n2.starts_with("user-")
                    || (!uid.is_empty() && n2 == format!("user@{uid}.service")))
            {
                return Some(e2.path());
            }
        }
    }
    None
}

fn app_slice() -> Option<PathBuf> {
    Some(user_service()?.join("app.slice"))
}

fn sanitize(group_id: &str) -> String {
    let mut out = String::new();
    for c in group_id.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "group".to_string()
    } else {
        trimmed.to_string()
    }
}

fn scope_path(group_id: &str) -> Option<PathBuf> {
    Some(app_slice()?.join(format!("app-trim-{}.scope", sanitize(group_id))))
}

fn current_cgroup(pid: u32) -> Option<String> {
    let raw = fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    let last = raw.lines().last()?;
    Some(last.split(':').nth(2)?.trim_start_matches('/').to_string())
}

fn write_file(path: &Path, value: &str) -> std::io::Result<()> {
    fs::write(path, format!("{value}\n"))
}

fn move_into(scope: &Path, pids: &[u32]) -> Vec<(u32, String)> {
    let mut originals = Vec::new();
    let procs_file = scope.join("cgroup.procs");
    for &pid in pids {
        if let Some(cg) = current_cgroup(pid) {
            originals.push((pid, cg));
        }
        let _ = write_file(&procs_file, &pid.to_string());
    }
    originals
}

fn move_back(originals: &[(u32, String)], fallback: Option<&Path>) {
    for (pid, cg) in originals {
        if !Path::new(&format!("/proc/{pid}")).exists() {
            continue;
        }
        let original_dir = Path::new("/sys/fs/cgroup").join(cg);
        let target = if original_dir.exists() {
            original_dir.join("cgroup.procs")
        } else if fs::create_dir_all(&original_dir).is_ok() {
            // systemd removed the old scope when it emptied, so put it back.
            original_dir.join("cgroup.procs")
        } else {
            match fallback {
                Some(parent) => home_scope(parent).join("cgroup.procs"),
                None => continue,
            }
        };
        let _ = write_file(&target, &pid.to_string());
    }
}

// a leaf scope that can hold processes when the original scope cannot be recreated.
fn home_scope(parent: &Path) -> PathBuf {
    let scope = parent.join("app-trim-home.scope");
    let _ = fs::create_dir_all(&scope);
    scope
}

fn any_member(scope: &Path, pids: &[u32]) -> bool {
    let Ok(procs) = fs::read_to_string(scope.join("cgroup.procs")) else {
        return false;
    };
    let members: Vec<&str> = procs.split_whitespace().collect();
    pids.iter()
        .any(|p| members.contains(&p.to_string().as_str()))
}

fn read_memory_high(scope: &Path) -> Option<u64> {
    let raw = fs::read_to_string(scope.join("memory.high")).ok()?;
    let t = raw.trim();
    if t == "max" {
        return Some(u64::MAX);
    }
    t.parse().ok()
}

fn read_freeze(scope: &Path) -> Option<u32> {
    fs::read_to_string(scope.join("cgroup.freeze"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn find_limit(state: &ActionState, group_id: &str) -> Option<usize> {
    state.limits.iter().position(|l| l.group_id == group_id)
}

fn find_freeze(state: &ActionState, group_id: &str) -> Option<usize> {
    state.frozen.iter().position(|f| f.group_id == group_id)
}

fn find_cpu_priority(state: &ActionState, group_id: &str) -> Option<usize> {
    state
        .cpu_priorities
        .iter()
        .position(|c| c.group_id == group_id)
}

pub fn limit(group_id: &str, name: &str, pids: &[u32], cap_bytes: u64) -> Result<u64, String> {
    let mut state = load();
    if find_limit(&state, group_id).is_some() {
        let _ = remove_limit(group_id);
        state = load();
    }
    let scope = scope_path(group_id).ok_or_else(|| "cannot find your user cgroup".to_string())?;
    fs::create_dir_all(&scope).map_err(|e| format!("cannot create scope: {e}"))?;
    let originals = move_into(&scope, pids);
    write_file(&scope.join("memory.high"), &cap_bytes.to_string())
        .map_err(|e| format!("cannot set memory.high: {e}"))?;
    let back =
        read_memory_high(&scope).ok_or_else(|| "cannot read memory.high back".to_string())?;
    if back != cap_bytes {
        let _ = write_file(&scope.join("memory.high"), "max");
        return Err(format!(
            "memory.high read back as {back}, wanted {cap_bytes}"
        ));
    }
    state.limits.push(Limit {
        group_id: group_id.to_string(),
        name: name.to_string(),
        cap_bytes,
        scope: scope.to_string_lossy().to_string(),
        originals,
    });
    save(&state);
    Ok(back)
}

pub fn remove_limit(group_id: &str) -> Result<(), String> {
    let mut state = load();
    let Some(i) = find_limit(&state, group_id) else {
        return Ok(());
    };
    let limit = state.limits.remove(i);
    let scope = PathBuf::from(&limit.scope);
    let _ = write_file(&scope.join("memory.high"), "max");
    let fallback = scope.parent().map(|p| p.to_path_buf());
    move_back(&limit.originals, fallback.as_deref());
    let _ = fs::remove_dir(&scope);
    save(&state);
    Ok(())
}

fn read_cpu_weight(scope: &Path) -> Option<u64> {
    fs::read_to_string(scope.join("cpu.weight"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

pub fn set_cpu_priority(
    group_id: &str,
    name: &str,
    pids: &[u32],
    weight: u64,
) -> Result<u64, String> {
    let mut state = load();
    if find_cpu_priority(&state, group_id).is_some() {
        let _ = remove_cpu_priority(group_id);
        state = load();
    }
    let scope = scope_path(group_id).ok_or_else(|| "cannot find your user cgroup".to_string())?;
    fs::create_dir_all(&scope).map_err(|e| format!("cannot create scope: {e}"))?;
    let originals = move_into(&scope, pids);
    write_file(&scope.join("cpu.weight"), &weight.to_string())
        .map_err(|e| format!("cannot set cpu.weight: {e}"))?;
    let back = read_cpu_weight(&scope).ok_or_else(|| "cannot read cpu.weight back".to_string())?;
    if back != weight {
        return Err(format!("cpu.weight read back as {back}, wanted {weight}"));
    }
    state.cpu_priorities.push(CpuPriority {
        group_id: group_id.to_string(),
        name: name.to_string(),
        scope: scope.to_string_lossy().to_string(),
        weight,
        originals,
    });
    save(&state);
    Ok(back)
}

pub fn remove_cpu_priority(group_id: &str) -> Result<(), String> {
    let mut state = load();
    let Some(i) = find_cpu_priority(&state, group_id) else {
        return Ok(());
    };
    let cp = state.cpu_priorities.remove(i);
    let scope = PathBuf::from(&cp.scope);
    let _ = write_file(&scope.join("cpu.weight"), "100");
    let fallback = scope.parent().map(|p| p.to_path_buf());
    move_back(&cp.originals, fallback.as_deref());
    let _ = fs::remove_dir(&scope);
    save(&state);
    Ok(())
}

pub fn freeze(group_id: &str, name: &str, pids: &[u32]) -> Result<(), String> {
    let mut state = load();
    if find_freeze(&state, group_id).is_some() {
        return Ok(());
    }
    let scope = scope_path(group_id).ok_or_else(|| "cannot find your user cgroup".to_string())?;
    let owned_scope = !scope.exists();
    let mut originals = Vec::new();
    if owned_scope {
        fs::create_dir_all(&scope).map_err(|e| format!("cannot create scope: {e}"))?;
        originals = move_into(&scope, pids);
        // moving can fail silently when the parent is not delegated; freezing
        // an empty scope would look like it worked while the app keeps running
        if !pids.is_empty() && !any_member(&scope, pids) {
            return Err("cannot move the app into its scope (cgroup not writable)".to_string());
        }
    }
    state.frozen.push(Freeze {
        group_id: group_id.to_string(),
        name: name.to_string(),
        scope: scope.to_string_lossy().to_string(),
        owned_scope,
        originals,
    });
    write_file(&scope.join("cgroup.freeze"), "1").map_err(|e| format!("cannot freeze: {e}"))?;
    let back = read_freeze(&scope).ok_or_else(|| "cannot read cgroup.freeze back".to_string())?;
    if back != 1 {
        return Err(format!("cgroup.freeze read back as {back}, wanted 1"));
    }
    save(&state);
    Ok(())
}

pub fn resume(group_id: &str) -> Result<(), String> {
    let mut state = load();
    let Some(i) = find_freeze(&state, group_id) else {
        return Ok(());
    };
    let f = state.frozen.remove(i);
    let scope = PathBuf::from(&f.scope);
    let _ = write_file(&scope.join("cgroup.freeze"), "0");
    if f.owned_scope {
        let fallback = scope.parent().map(|p| p.to_path_buf());
        move_back(&f.originals, fallback.as_deref());
        let _ = fs::remove_dir(&scope);
    }
    save(&state);
    Ok(())
}

pub fn release_all() -> Result<(), String> {
    let state = load();
    for l in &state.limits {
        let _ = remove_limit(&l.group_id);
    }
    for f in &state.frozen {
        let _ = resume(&f.group_id);
    }
    Ok(())
}

pub fn quit(group_id: &str, root_pid: u32, pids: &[u32]) -> Result<(), String> {
    // Try graceful close first
    let _ = std::process::Command::new("kill")
        .arg("-TERM")
        .arg(root_pid.to_string())
        .status();
    for _ in 0..50 {
        if !Path::new(&format!("/proc/{root_pid}")).exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    let remaining: Vec<u32> = pids
        .iter()
        .copied()
        .filter(|p| Path::new(&format!("/proc/{p}")).exists())
        .collect();
    if remaining.is_empty() {
        return Ok(());
    }

    // Try cgroup.kill if the app has its own scope
    if let Some(scope) = scope_path(group_id) {
        if scope.exists() {
            // Try cgroup.kill via trim-apply (handles permission issues)
            if trim_apply_cgroup_kill(&scope.to_string_lossy()).is_ok() {
                return Ok(());
            }
        }
    }

    // Fallback: SIGKILL each process via trim-apply
    trim_apply_process_kill(&remaining).or_else(|_| {
        // Final fallback: direct kill
        for p in &remaining {
            let _ = std::process::Command::new("kill")
                .arg("-KILL")
                .arg(p.to_string())
                .status();
        }
        Ok(())
    })
}

// reflect limits and freezes in the groups the ui already has.
pub fn apply_action_state(groups: &mut [AppGroup]) {
    let state = load();
    for g in groups.iter_mut() {
        g.cap_bytes = state
            .limits
            .iter()
            .find(|l| l.group_id == g.group_id)
            .map(|l| l.cap_bytes);
        g.frozen = state.frozen.iter().any(|f| f.group_id == g.group_id);
        g.cpu_weight = state
            .cpu_priorities
            .iter()
            .find(|c| c.group_id == g.group_id)
            .map(|c| c.weight);
    }
}

// freeze and reclaim memory. returns a short note naming the method used.
pub fn freeze_reclaim(
    group_id: &str,
    name: &str,
    pids: &[u32],
    target_bytes: u64,
) -> Result<String, String> {
    let mut state = load();
    let scope = scope_path(group_id).ok_or_else(|| "cannot find your user cgroup".to_string())?;
    let owned_scope = !scope.exists();
    let mut originals = Vec::new();
    if owned_scope {
        std::fs::create_dir_all(&scope).map_err(|e| format!("cannot create scope: {e}"))?;
        originals = move_into(&scope, pids);
    }
    // freeze
    write_file(&scope.join("cgroup.freeze"), "1").map_err(|e| format!("cannot freeze: {e}"))?;
    // track
    if find_freeze(&state, group_id).is_none() {
        state.frozen.push(Freeze {
            group_id: group_id.to_string(),
            name: name.to_string(),
            scope: scope.to_string_lossy().to_string(),
            owned_scope,
            originals: originals.clone(),
        });
        save(&state);
    }

    let reclaim_file = scope.join("memory.reclaim");
    let method = if reclaim_file.exists() {
        // reclaim in 256 MiB steps
        let step: u64 = 256 * 1024 * 1024;
        let mut remaining = target_bytes;
        let mut eagains = 0;
        let start = std::time::Instant::now();
        while remaining > 0 && start.elapsed().as_secs() < 20 && eagains < 2 {
            let chunk = remaining.min(step);
            match write_file(&reclaim_file, &chunk.to_string()) {
                Ok(()) => {
                    remaining = remaining.saturating_sub(chunk);
                    eagains = 0;
                }
                Err(e) => {
                    if e.raw_os_error() == Some(11) {
                        eagains += 1;
                    } else {
                        break;
                    }
                }
            }
        }
        "memory.reclaim".to_string()
    } else {
        // fallback: lower memory.high to 25% of current, wait, restore
        let orig_high = read_memory_high(&scope).unwrap_or(u64::MAX);
        let cur = read_memory_high(&scope).unwrap_or(target_bytes);
        let low = (cur / 4).max(256 * 1024 * 1024);
        let _ = write_file(&scope.join("memory.high"), &low.to_string());
        let start = std::time::Instant::now();
        while start.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            // stop when memory stops dropping: simple time bound
            if start.elapsed().as_secs() >= 5 {
                break;
            }
        }
        let _ = write_file(&scope.join("memory.high"), &orig_high.to_string());
        "memory.high fallback".to_string()
    };
    Ok(method)
}

// trim-apply helper for privileged cgroup operations
#[allow(dead_code)]
fn trim_apply_write_cgroup(path: &str, value: &str) -> Result<(), String> {
    let plan = serde_json::json!({
        "ops": [{
            "op": "cgroup_write",
            "path": path,
            "value": value
        }]
    });
    call_trim_apply(&plan.to_string())
}

#[allow(dead_code)]
fn trim_apply_cgroup_kill(path: &str) -> Result<(), String> {
    let plan = serde_json::json!({
        "ops": [{
            "op": "cgroup_kill",
            "path": path
        }]
    });
    call_trim_apply(&plan.to_string())
}

#[allow(dead_code)]
fn trim_apply_process_kill(pids: &[u32]) -> Result<(), String> {
    let plan = serde_json::json!({
        "ops": [{
            "op": "process_kill",
            "pids": pids
        }]
    });
    call_trim_apply(&plan.to_string())
}

fn call_trim_apply(plan_json: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::Command;
    let mut child = Command::new("trim-apply")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot spawn trim-apply: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(plan_json.as_bytes())
            .map_err(|e| format!("write stdin: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("wait trim-apply: {e}"))?;
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.contains("\"ok\":true") {
            Ok(())
        } else {
            Err(format!("trim-apply failed: {stdout}"))
        }
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("trim-apply error: {stderr}"))
    }
}
