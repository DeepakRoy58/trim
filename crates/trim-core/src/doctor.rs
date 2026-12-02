// doctor: health checks. ok / needs / unavailable, with a fix hint.
use std::path::Path;

pub struct Check {
    pub name: String,
    pub ok: bool,
    pub status: String,
    pub fix: String,
}

fn run(name: &str, ok: bool, status: String, fix: &str) -> Check {
    Check {
        name: name.into(),
        ok,
        status,
        fix: fix.into(),
    }
}

fn in_slice(ctl: &str) -> bool {
    std::fs::read_to_string("/sys/fs/cgroup/user.slice/cgroup.subtree_control")
        .map(|s| s.split_whitespace().any(|x| x == ctl))
        .unwrap_or(false)
}

fn delegated() -> bool {
    in_slice("memory") && in_slice("cpu")
}

pub fn checks() -> Vec<Check> {
    let mut out = vec![];
    out.push(run(
        "cgroup v2",
        Path::new("/sys/fs/cgroup/cgroup.controllers").exists(),
        if Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
            "ok".into()
        } else {
            "unavailable".into()
        },
        "use a kernel with cgroup v2 (modern distros)",
    ));
    out.push(run(
        "psi enabled",
        crate::psi::memory_pressure().is_some(),
        if crate::psi::memory_pressure().is_some() {
            "ok".into()
        } else {
            "unavailable".into()
        },
        "kernel with psi (5.13+); daemon falls back to a 2s timer",
    ));
    out.push(run(
        "memory controller delegated",
        delegated(),
        if delegated() {
            "ok".into()
        } else {
            "needs".into()
        },
        "echo +memory +cpu > /sys/fs/cgroup/user.slice/cgroup.subtree_control",
    ));
    out.push(run(
        "helper installed",
        Path::new("/usr/lib/trim/trim-apply").exists(),
        if Path::new("/usr/lib/trim/trim-apply").exists() {
            "ok".into()
        } else {
            "needs".into()
        },
        "sudo scripts/install-helper.sh",
    ));
    out.push(run(
        "hyprland socket found",
        Path::new("/run/hypr/$XDG_RUNTIME_DIR-trim.sock").exists()
            || Path::new("/run/user/1000/hypr/hyprland.sock").exists()
            || Path::new("/run/user/1000/wayland-1").exists(),
        "detected".into(),
        "run trimd under Hyprland or other compositor",
    ));
    out
}
