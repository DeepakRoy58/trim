// trim-control: effectors. cgroup writes, protect, limit, freeze, reclaim, journal.
use trim_core::actions::{self, ActionState};

pub mod idle;
pub mod rules_apply;

pub fn dry_run() -> bool {
    std::env::var("TRIM_DRY_RUN").is_ok()
}

pub fn limit(app: &str, pids: &[u32], size_bytes: u64) -> Result<u64, String> {
    if dry_run() {
        return Ok(size_bytes);
    }
    actions::limit(app, app, pids, size_bytes)
}

pub fn remove_limit(app: &str) -> Result<(), String> {
    if dry_run() {
        return Ok(());
    }
    actions::remove_limit(app)
}

pub fn freeze(app: &str, pids: &[u32]) -> Result<(), String> {
    if dry_run() {
        return Ok(());
    }
    actions::freeze(app, app, pids)
}

pub fn resume(app: &str) -> Result<(), String> {
    if dry_run() {
        return Ok(());
    }
    actions::resume(app)
}

pub fn protect(scope_group: &str) {
    // log protection; the kernel memory.low set lives in trimd.
    let _ = scope_group;
}

pub fn state() -> ActionState {
    actions::load()
}

/// undo the most recent action Trim took. returns the sentence it wrote.
pub fn undo_last() -> Result<Option<String>, String> {
    for entry in trim_core::journal::last(100) {
        match entry.kind.as_str() {
            "limit" | "rule-limit" => {
                match entry.prev_cap {
                    Some(cap) => {
                        actions::limit(&entry.group_id, &entry.app, &[], cap)?;
                    }
                    None => {
                        actions::remove_limit(&entry.group_id)?;
                    }
                }
                let sentence = format!("Undid the memory cap on {}.", entry.app);
                trim_core::journal::record("undo", &entry.app, &entry.group_id, &sentence, None);
                return Ok(Some(sentence));
            }
            "freeze" | "rule-freeze" => {
                actions::resume(&entry.group_id)?;
                let sentence = format!("Woke {} back up.", entry.app);
                trim_core::journal::record("undo", &entry.app, &entry.group_id, &sentence, None);
                return Ok(Some(sentence));
            }
            _ => continue,
        }
    }
    Ok(None)
}

/// release every limit and freeze Trim applied.
pub fn release_all() -> Result<(), String> {
    actions::release_all()
}

/// close an app gracefully, then force kill if needed.
pub fn quit(group_id: &str, root_pid: u32, pids: &[u32]) -> Result<(), String> {
    actions::quit(group_id, root_pid, pids)
}

/// run a command with launch guard - makes room before starting.
pub fn run_guarded(cmd: &[String]) -> Result<(), String> {
    if cmd.is_empty() {
        return Err("usage: trim run -- <command>".to_string());
    }

    // Get current memory state
    let sample = trim_core::sampler::sample();
    let total_kb = sample.mem.total_kb;
    let available_kb = sample.mem.available_kb;
    let _used_kb = total_kb.saturating_sub(available_kb);

    // Try to get predicted peak for this command
    let predicted_peak = predicted_peak_bytes(&cmd[0]);

    // If we have a prediction, check if we need to make room
    if let Some(peak) = predicted_peak {
        let needed = peak.saturating_sub(available_kb * 1024);
        if needed > 0 {
            // Try to reclaim from idle apps
            reclaim_for_launch(needed)?;
        }
    }

    // Run the command
    std::process::Command::new(&cmd[0])
        .args(&cmd[1..])
        .status()
        .map_err(|e| format!("cannot run command: {e}"))?;

    Ok(())
}

/// Get predicted peak memory for an executable (90th percentile of past runs)
fn predicted_peak_bytes(_exe: &str) -> Option<u64> {
    // Read from history database
    None // trim_core::store::get_predicted_peak(exe) - needs async
}

/// Reclaim memory from idle apps to make room for launch
fn reclaim_for_launch(need_bytes: u64) -> Result<(), String> {
    let sample = trim_core::sampler::sample();
    let groups = sample.app_groups;

    // Sort by idle time (most idle first)
    let mut candidates: Vec<_> = groups
        .iter()
        .filter(|g| !g.focused && !g.protected && !trim_core::protected::is_protected(&g.name))
        .filter(|g| !g.frozen)
        .collect();

    candidates.sort_by_key(|g| idle::idle_seconds(&g.name));
    candidates.reverse(); // Most idle first

    let mut reclaimed = 0u64;
    for g in candidates {
        if reclaimed >= need_bytes {
            break;
        }
        // Freeze and reclaim
        let _ = freeze(&g.group_id, &g.pids);
        let _ = actions::freeze_reclaim(
            &g.group_id,
            &g.name,
            &g.pids,
            (need_bytes - reclaimed).min(g.pss_kb * 1024),
        );
        reclaimed += g.pss_kb * 1024; // approximate
    }

    if reclaimed < need_bytes {
        Err(format!(
            "could only reclaim {} of {} bytes",
            reclaimed, need_bytes
        ))
    } else {
        Ok(())
    }
}
