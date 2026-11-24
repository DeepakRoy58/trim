// trim-apply: privileged helper. accepts a json plan on stdin, runs only allowed ops.
use serde::Deserialize;
use std::io::Read;
use std::path::Path;
use std::process::Command;

#[derive(Deserialize)]
struct Plan {
    ops: Vec<Op>,
}

#[derive(Deserialize, Clone)]
#[serde(tag = "op")]
enum Op {
    #[serde(rename = "install_package")]
    InstallPackage { name: String },
    #[serde(rename = "write_file")]
    WriteFile { path: String, content: String },
    #[serde(rename = "enable_service")]
    EnableService { name: String },
    #[serde(rename = "disable_service")]
    DisableService { name: String },
    #[serde(rename = "set_sysctl")]
    SetSysctl { key: String, value: String },
}

const ALLOWED_PACKAGES: &[&str] = &["zram-generator", "systemd-zram-generator", "earlyoom"];
const ALLOWED_PATHS: &[&str] = &["/etc/systemd/zram-generator.conf", "/etc/sysctl.d/99-trim.conf"];
const ALLOWED_SERVICES: &[&str] = &[
    "earlyoom.service",
    "systemd-zram-generator.service",
    "trim.service",
];
const ALLOWED_SYSCTL: &[&str] = &[
    "vm.swappiness",
    "vm.vfs_cache_pressure",
    "vm.dirty_ratio",
    "vm.dirty_background_ratio",
];

fn validate(op: &Op) -> Result<(), String> {
    match op {
        Op::InstallPackage { name } => {
            if ALLOWED_PACKAGES.contains(&name.as_str()) {
                Ok(())
            } else {
                Err(format!("package not allowed: {name}"))
            }
        }
        Op::WriteFile { path, .. } => {
            if ALLOWED_PATHS.contains(&path.as_str()) {
                Ok(())
            } else {
                Err(format!("path not allowed: {path}"))
            }
        }
        Op::EnableService { name } | Op::DisableService { name } => {
            if ALLOWED_SERVICES.contains(&name.as_str()) {
                Ok(())
            } else {
                Err(format!("service not allowed: {name}"))
            }
        }
        Op::SetSysctl { key, .. } => {
            if ALLOWED_SYSCTL.contains(&key.as_str()) {
                Ok(())
            } else {
                Err(format!("sysctl key not allowed: {key}"))
            }
        }
    }
}

fn which(program: &str) -> bool {
    let Ok(path) = std::env::var("PATH") else { return false };
    path.split(':')
        .any(|dir| Path::new(dir).join(program).is_file())
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} failed with status {status}"))
    }
}

// package names differ between distributions.
fn apt_name(name: &str) -> &str {
    match name {
        "zram-generator" | "systemd-zram-generator" => "zram-tools",
        other => other,
    }
}

fn install_package(name: &str) -> Result<(), String> {
    if which("pacman") {
        run("pacman", &["-S", "--needed", "--noconfirm", name])
    } else if which("apt-get") {
        run("apt-get", &["install", "-y", apt_name(name)])
    } else if which("dnf") {
        run("dnf", &["install", "-y", name])
    } else {
        Err("no supported package manager found".to_string())
    }
}

fn backup(path: &str) {
    let Ok(home) = std::env::var("HOME") else { return };
    let backup_dir = format!("{home}/.local/share/trim/backups");
    let _ = std::fs::create_dir_all(&backup_dir);
    if let Ok(content) = std::fs::read_to_string(path) {
        let name = path.replace('/', "_");
        let _ = std::fs::write(format!("{backup_dir}/{name}.bak"), content);
    }
}

fn write_file(path: &str, content: &str) -> Result<(), String> {
    backup(path);
    std::fs::write(path, content).map_err(|e| format!("cannot write {path}: {e}"))
}

fn set_sysctl(key: &str, value: &str) -> Result<(), String> {
    let path = format!("/proc/sys/{key}");
    std::fs::write(&path, value).map_err(|e| format!("cannot write {path}: {e}"))
}

fn apply(op: &Op) -> Result<(), String> {
    match op {
        Op::InstallPackage { name } => install_package(name),
        Op::WriteFile { path, content } => write_file(path, content),
        Op::EnableService { name } => run("systemctl", &["enable", "--now", name]),
        Op::DisableService { name } => run("systemctl", &["disable", "--now", name]),
        Op::SetSysctl { key, value } => set_sysctl(key, value),
    }
}

fn op_name(op: &Op) -> &'static str {
    match op {
        Op::InstallPackage { .. } => "install_package",
        Op::WriteFile { .. } => "write_file",
        Op::EnableService { .. } => "enable_service",
        Op::DisableService { .. } => "disable_service",
        Op::SetSysctl { .. } => "set_sysctl",
    }
}

fn main() {
    let mut buf = String::new();
    let _ = std::io::stdin().read_to_string(&mut buf);
    let plan: Plan = match serde_json::from_str(&buf) {
        Ok(p) => p,
        Err(e) => {
            println!(r#"{{"ok":false,"error":"bad plan: {e}"}}"#);
            return;
        }
    };
    let mut applied = 0;
    for op in &plan.ops {
        if let Err(e) = validate(op) {
            println!(r#"{{"ok":false,"op":"{}","error":"{}"}}"#, op_name(op), e);
            return;
        }
    }
    for op in &plan.ops {
        match apply(op) {
            Ok(()) => {
                applied += 1;
                println!(r#"{{"ok":true,"op":"{}"}}"#, op_name(op));
            }
            Err(e) => {
                println!(r#"{{"ok":false,"op":"{}","error":"{}"}}"#, op_name(op), e);
                return;
            }
        }
    }
    println!(r#"{{"ok":true,"applied":{applied}}}"#);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_package() {
        let op = Op::InstallPackage { name: "curl".into() };
        assert!(validate(&op).unwrap_err().contains("not allowed"));
    }

    #[test]
    fn accepts_known_package() {
        let op = Op::InstallPackage { name: "earlyoom".into() };
        assert!(validate(&op).is_ok());
    }

    #[test]
    fn rejects_unknown_path() {
        let op = Op::WriteFile { path: "/etc/passwd".into(), content: String::new() };
        assert!(validate(&op).unwrap_err().contains("not allowed"));
    }

    #[test]
    fn rejects_unknown_service() {
        let op = Op::EnableService { name: "sshd.service".into() };
        assert!(validate(&op).unwrap_err().contains("not allowed"));
    }

    #[test]
    fn rejects_unknown_sysctl() {
        let op = Op::SetSysctl { key: "kernel.core_pattern".into(), value: "x".into() };
        assert!(validate(&op).unwrap_err().contains("not allowed"));
    }

    #[test]
    fn maps_arch_names_to_debian_names() {
        assert_eq!(apt_name("zram-generator"), "zram-tools");
        assert_eq!(apt_name("earlyoom"), "earlyoom");
    }
}
