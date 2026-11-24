// trim cli: status, apps, run, stalls.
use anyhow::Result;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn fetch(cmd: &str) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut s = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    s.write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes()).ok()?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}

fn gib(kb: u64) -> String { format!("{:.2}", kb as f64 / 1_048_576.0) }

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("status");
    match cmd {
        "history" => {
            let pts = trim_core::blackbox::last(30);
            for p in &pts { println!("{} {}MiB temp={:.1} pressure_high={}", p.ts, p.used_mb, p.temp_c, p.pressure_high); }
            println!("samples: {}", pts.len());
        }
        "report" => {
            println!("classification: {:?}", trim_core::blackbox::classify());
            let pts = trim_core::blackbox::last(10);
            if let Some(l) = pts.last() { println!("last: {}MiB temp={:.1}", l.used_mb, l.temp_c); }
        }
        "status" => {
            if let Some(s) = fetch("sample") {
                let used = s["mem"]["total_kb"].as_u64().unwrap_or(0) - s["mem"]["available_kb"].as_u64().unwrap_or(0);
                let total = s["mem"]["total_kb"].as_u64().unwrap_or(0);
                println!("used: {} of {}", gib(used), gib(total));
                let pressure = s["pressure"]["some_avg10"].as_f64().unwrap_or(0.0);
                println!("pressure: {:.1}", pressure);
                println!("stall_s: {}", s["stall_s"].as_u64().unwrap_or(0));
            } else {
                println!("trimd not running");
            }
        }
        "apps" => {
            if let Some(s) = fetch("sample") {
                for g in s["app_groups"].as_array().unwrap_or(&vec![]).iter() {
                    println!("{}: {} {}", g["name"].as_str().unwrap_or(""), gib(g["pss_kb"].as_u64().unwrap_or(0)), if g["focused"].as_bool().unwrap_or(false) { "(focused)" } else { "" });
                }
            } else { println!("trimd not running"); }
        }
        "wrap" => {
            let desktop = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if desktop.is_empty() { println!("usage: trim wrap {desktop}"); return Ok(()); }
            let src = std::fs::read_to_string(desktop).map_err(|e| anyhow::anyhow!(e.to_string()))?;
            let name = std::path::Path::new(desktop).file_name().unwrap().to_string_lossy().to_string();
            let dst = format!("/home/deepakroy/.local/share/applications/trim-{name}");
            if let Some(pos) = src.find("Exec=") {
                let after = src[pos+5..].to_string();
                let e = after.find("\n").unwrap_or(after.len());
                let orig = after[..e].trim().to_string();
                let new = format!("Exec=trim run -- {}", orig);
                let _ = std::fs::create_dir_all("/home/deepakroy/.local/share/applications");
                let _ = std::fs::write(&dst, src.replace(&format!("Exec={orig}"), &new));
                println!("wrapped to {}", dst);
            } else {
                println!("no Exec line found");
            }
        }
        "unwrap" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let dst = format!("/home/deepakroy/.local/share/applications/trim-{name}");
            let _ = std::fs::remove_file(&dst);
            println!("unwrapped");
        }
        "stalls" => {
            if let Some(s) = fetch("sample") {
                let v = s["stall_s"].as_u64().unwrap_or(0);
                let p = s["pressure"]["some_avg10"].as_f64().unwrap_or(0.0);
                println!("stalls last hour: {}s (pressure some {:.1}%)", v, p);
            } else { println!("trimd not running"); }
        }
        "run" => {
            let s = fetch("sample").unwrap_or_default();
            let used = s["mem"]["total_kb"].as_u64().unwrap_or(0) - s["mem"]["available_kb"].as_u64().unwrap_or(0);
            let mut cmd_args: Vec<String> = args.iter().skip(2).cloned().collect();
            if let Some(i) = cmd_args.iter().position(|x| x == "--") { cmd_args = cmd_args[i+1..].to_vec(); }
            if cmd_args.is_empty() { println!("usage: trim run -- cmd"); return Ok(()); }
            println!("starting {} (used: {})...", cmd_args[0], gib(used));
            let _ = std::process::Command::new(&cmd_args[0]).args(&cmd_args[1..]).status();
        }
        _ => println!("unknown command: {cmd}"),
    }
    Ok(())
}
