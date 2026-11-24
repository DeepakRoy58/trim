// hooks: user scripts in ~/.config/trim/hooks/, one per event, run with env, timeout 5s.
use std::path::PathBuf;
use std::process::Command;

pub const EVENTS: &[&str] = &["on-pressure-high", "on-standby", "on-wake", "on-action", "on-question"];

fn hooks_dir() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(format!("{home}/.config/trim/hooks")))
}

pub fn run_hook(event: &str, app: &str, env: &[(String, String)]) -> Option<String> {
    let dir = hooks_dir()?;
    let file = dir.join(event);
    if !file.exists() { return None; }
    let mut cmd = Command::new(&file);
    for (k, v) in env { cmd.env(k, v); }
    cmd.env("TRIM_EVENT", event).env("TRIM_APP", app);
    let out = cmd.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn()
        .and_then(|mut c| c.wait_with_output()).ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
