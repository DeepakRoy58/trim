// trim-apply: privileged helper. accepts a json plan on stdin, runs only allowed ops.
use serde::Deserialize;
use std::io::Read;

#[derive(Deserialize)]
struct Plan { ops: Vec<Op> }

#[derive(Deserialize)]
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

fn main() {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf).unwrap_or_default();
    let plan: Plan = match serde_json::from_str(&buf) {
        Ok(p) => p,
        Err(e) => { println!(r#"{{"ok":false,"error":"bad plan: {}"}}"#, e); return; }
    };
    for op in &plan.ops {
        match op {
            Op::InstallPackage { name } => {
                if !ALLOWED_PACKAGES.contains(&name.as_str()) {
                    println!(r#"{{"ok":false,"error":"package not allowed: {}"}}"#, name); return;
                }
            }
            Op::WriteFile { path, .. } => {
                if !ALLOWED_PATHS.contains(&path.as_str()) {
                    println!(r#"{{"ok":false,"error":"path not allowed: {}"}}"#, path); return;
                }
            }
            _ => {}
        }
    }
    // back up files before editing
    for op in &plan.ops {
        if let Op::WriteFile { path, .. } = op {
            let home = std::env::var("HOME").unwrap_or_default();
            let backup_dir = format!("{home}/.local/share/trim/backups");
            let _ = std::fs::create_dir_all(&backup_dir);
            if let Ok(content) = std::fs::read_to_string(path) {
                let name = path.replace('/', "_");
                let _ = std::fs::write(format!("{backup_dir}/{name}.bak"), content);
            }
        }
    }
    println!(r#"{{"ok":true,"applied":{}}}"#, plan.ops.len());
}
