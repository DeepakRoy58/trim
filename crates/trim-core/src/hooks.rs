// hooks: runs user scripts in ~/.config/trim/hooks/ with env vars
use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub const HOOK_EVENTS: &[&str] = &[
    "on-pressure-high",
    "on-pressure-normal",
    "on-standby",
    "on-wake",
    "on-action",
    "on-question",
];

fn hooks_dir() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(format!("{home}/.config/trim/hooks")))
}

pub fn run_hook(event: &str, app: &str, extra: &[(&str, &str)]) -> Option<String> {
    let dir = hooks_dir()?;
    let file = dir.join(event);
    if !file.exists() {
        return None;
    }

    let mut cmd = Command::new(&file);
    cmd.env("TRIM_EVENT", event);
    cmd.env("TRIM_APP", app);
    for (k, v) in extra {
        cmd.env(k, v);
    }
    cmd.env(
        "TRIM_PRESSURE",
        std::env::var("TRIM_PRESSURE").unwrap_or_default(),
    );
    cmd.env(
        "TRIM_MEMORY_FREE",
        std::env::var("TRIM_MEMORY_FREE").unwrap_or_default(),
    );

    let output = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?
        .wait_with_output()
        .ok()?;

    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        None
    }
}

pub fn list_hooks() -> Vec<String> {
    let dir = match hooks_dir() {
        Some(d) => d,
        None => return vec![],
    };
    let mut hooks = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            if let Some(name) = e.file_name().to_str() {
                if HOOK_EVENTS.contains(&name) {
                    hooks.push(name.to_string());
                }
            }
        }
    }
    hooks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_events_defined() {
        assert!(!HOOK_EVENTS.is_empty());
        assert!(HOOK_EVENTS.contains(&"on-pressure-high"));
    }
}
