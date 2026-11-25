// trim-control: effectors. cgroup writes, protect, limit, freeze, reclaim, journal.
use trim_core::actions::{self, ActionState};

pub mod idle;
pub mod rules_apply;

pub fn dry_run() -> bool { std::env::var("TRIM_DRY_RUN").is_ok() }

pub fn limit(app: &str, pids: &[u32], size_bytes: u64) -> Result<u64, String> {
    if dry_run() { return Ok(size_bytes); }
    actions::limit(app, app, pids, size_bytes)
}

pub fn remove_limit(app: &str) -> Result<(), String> {
    if dry_run() { return Ok(()); }
    actions::remove_limit(app)
}

pub fn freeze(app: &str, pids: &[u32]) -> Result<(), String> {
    if dry_run() { return Ok(()); }
    actions::freeze(app, app, pids)
}

pub fn resume(app: &str) -> Result<(), String> {
    if dry_run() { return Ok(()); }
    actions::resume(app)
}

pub fn protect(scope_group: &str) {
    // log protection; the kernel memory.low set lives in trimd.
    let _ = scope_group;
}

pub fn state() -> ActionState { actions::load() }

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
