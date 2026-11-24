// trim-control: effectors. cgroup writes, protect, limit, freeze, reclaim, journal.
use trim_core::actions::{self, ActionState};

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
