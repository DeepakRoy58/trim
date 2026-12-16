// trim cli: status, apps, run, stalls.
use anyhow::Result;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn get_groups(s: &serde_json::Value) -> &Vec<serde_json::Value> {
    static EMPTY: Vec<serde_json::Value> = Vec::new();
    s["app_groups"].as_array().unwrap_or(&EMPTY)
}

fn fetch(cmd: &str) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut s = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    s.write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes())
        .ok()?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}

fn gib(kb: u64) -> String {
    format!("{:.2}", kb as f64 / 1_048_576.0)
}

fn fmt_size(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;
    if bytes >= GIB && bytes.is_multiple_of(GIB) {
        format!("{}GiB", bytes / GIB)
    } else if bytes >= MIB {
        format!("{}MiB", bytes / MIB)
    } else {
        format!("{}KiB", bytes / 1024)
    }
}

fn fmt_after(d: Option<trim_policy::rules::Duration>) -> String {
    match d {
        None => String::new(),
        Some(d) if d.seconds % 3600 == 0 => format!(" after {}h idle", d.seconds / 3600),
        Some(d) if d.seconds % 60 == 0 => format!(" after {}m idle", d.seconds / 60),
        Some(d) => format!(" after {}s idle", d.seconds),
    }
}

fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Some(n) = s.strip_suffix("GiB") {
        return n
            .trim()
            .parse::<f64>()
            .ok()
            .map(|v| (v * 1024.0 * 1024.0 * 1024.0) as u64);
    }
    if let Some(n) = s.strip_suffix("MiB") {
        return n
            .trim()
            .parse::<f64>()
            .ok()
            .map(|v| (v * 1024.0 * 1024.0) as u64);
    }
    if let Some(n) = s.strip_suffix("KiB") {
        return n.trim().parse::<f64>().ok().map(|v| (v * 1024.0) as u64);
    }
    if let Some(n) = s.strip_suffix("GB") {
        return n.trim().parse::<u64>().ok().map(|v| v * 1000 * 1000 * 1000);
    }
    if let Some(n) = s.strip_suffix("MB") {
        return n.trim().parse::<u64>().ok().map(|v| v * 1000 * 1000);
    }
    if let Some(n) = s.strip_suffix("KB") {
        return n.trim().parse::<u64>().ok().map(|v| v * 1000);
    }
    s.parse::<u64>().ok()
}

fn main() -> Result<()> {
    restore_sigpipe();
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("status");
    match cmd {
        "history" => {
            let pts = trim_core::blackbox::last(30);
            for p in &pts {
                println!(
                    "{} {}MiB temp={:.1} pressure_high={}",
                    p.ts, p.used_mb, p.temp_c, p.pressure_high
                );
            }
            println!("samples: {}", pts.len());
        }
        "report" => {
            println!("classification: {:?}", trim_core::blackbox::classify());
            let pts = trim_core::blackbox::last(10);
            if let Some(l) = pts.last() {
                println!("last: {}MiB temp={:.1}", l.used_mb, l.temp_c);
            }
        }
        "rules" => match trim_policy::rules::load() {
            Ok(rules) if rules.is_empty() => {
                println!("no rules");
                if let Some(p) = trim_policy::rules::config_path() {
                    println!("add them in {}", p.display());
                }
            }
            Ok(rules) => {
                for r in &rules {
                    println!("when focus = \"{}\"", r.focus);
                    for a in &r.actions {
                        match a {
                            trim_policy::rules::Action::Limit { app, bytes } => {
                                println!("  limit \"{}\" to {}", app, fmt_size(*bytes));
                            }
                            trim_policy::rules::Action::Freeze { app, after } => {
                                println!("  freeze \"{}\"{}", app, fmt_after(*after));
                            }
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("rules error: {e}");
                std::process::exit(1);
            }
        },
        "undo" => match trim_control::undo_last() {
            Ok(Some(sentence)) => println!("{sentence}"),
            Ok(None) => println!("nothing to undo"),
            Err(e) => {
                eprintln!("cannot undo: {e}");
                std::process::exit(1);
            }
        },
        "release" => match trim_control::release_all() {
            Ok(()) => println!("Released every limit and freeze Trim applied."),
            Err(e) => {
                eprintln!("cannot release: {e}");
                std::process::exit(1);
            }
        },
        "journal" => {
            for entry in
                trim_core::journal::last(args.get(2).and_then(|n| n.parse().ok()).unwrap_or(20))
            {
                println!("{} {} {}", entry.ts, entry.kind, entry.sentence);
            }
        }
        "status" => {
            if let Some(s) = fetch("sample") {
                let used = s["mem"]["total_kb"].as_u64().unwrap_or(0)
                    - s["mem"]["available_kb"].as_u64().unwrap_or(0);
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
                let groups = get_groups(&s);
                for g in groups {
                    println!(
                        "{}: {} {}",
                        g["name"].as_str().unwrap_or(""),
                        gib(g["pss_kb"].as_u64().unwrap_or(0)),
                        if g["focused"].as_bool().unwrap_or(false) {
                            "(focused)"
                        } else {
                            ""
                        }
                    );
                }
            } else {
                println!("trimd not running");
            }
        }
        "wrap" => {
            let desktop = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if desktop.is_empty() {
                println!("usage: trim wrap {desktop}");
                return Ok(());
            }
            let src =
                std::fs::read_to_string(desktop).map_err(|e| anyhow::anyhow!(e.to_string()))?;
            let name = std::path::Path::new(desktop)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();
            let home = std::env::var("HOME").unwrap_or_default();
            let apps_dir = format!("{home}/.local/share/applications");
            let dst = format!("{apps_dir}/trim-{name}");
            if let Some(pos) = src.find("Exec=") {
                let after = src[pos + 5..].to_string();
                let e = after.find("\n").unwrap_or(after.len());
                let orig = after[..e].trim().to_string();
                let new = format!("Exec=trim run -- {}", orig);
                let _ = std::fs::create_dir_all(&apps_dir);
                let _ = std::fs::write(&dst, src.replace(&format!("Exec={orig}"), &new));
                println!("wrapped to {}", dst);
            } else {
                println!("no Exec line found");
            }
        }
        "unwrap" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let home = std::env::var("HOME").unwrap_or_default();
            let dst = format!("{home}/.local/share/applications/trim-{name}");
            let _ = std::fs::remove_file(&dst);
            println!("unwrapped");
        }
        "stalls" => {
            if let Some(s) = fetch("sample") {
                let v = s["stall_s"].as_u64().unwrap_or(0);
                let p = s["pressure"]["some_avg10"].as_f64().unwrap_or(0.0);
                println!("stalls last hour: {}s (pressure some {:.1}%)", v, p);
            } else {
                println!("trimd not running");
            }
        }
        "run" => {
            let s = fetch("sample").unwrap_or_default();
            let used = s["mem"]["total_kb"].as_u64().unwrap_or(0)
                - s["mem"]["available_kb"].as_u64().unwrap_or(0);
            let mut cmd_args: Vec<String> = args.iter().skip(2).cloned().collect();
            if let Some(i) = cmd_args.iter().position(|x| x == "--") {
                cmd_args = cmd_args[i + 1..].to_vec();
            }
            if cmd_args.is_empty() {
                println!("usage: trim run -- cmd");
                return Ok(());
            }
            println!("starting {} (used: {})...", cmd_args[0], gib(used));
            let _ = std::process::Command::new(&cmd_args[0])
                .args(&cmd_args[1..])
                .status();
        }
        "limit" => {
            let app = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let size = args.get(3).map(|s| s.as_str()).unwrap_or("");
            if app.is_empty() || size.is_empty() {
                println!("usage: trim limit <app> <size>");
                return Ok(());
            }
            let bytes = parse_size(size).unwrap_or(0);
            if bytes == 0 {
                println!("invalid size: {size}");
                return Ok(());
            }
            let s = fetch("sample").unwrap_or_default();
            let groups = get_groups(&s);
            let group = groups.iter().find(|g| g["name"].as_str() == Some(app));
            let group_id = group.and_then(|g| g["group_id"].as_str()).unwrap_or("");
            let pids: Vec<u32> = group
                .and_then(|g| g["pids"].as_array())
                .map(|p| {
                    p.iter()
                        .filter_map(|v| v.as_u64().map(|x| x as u32))
                        .collect()
                })
                .unwrap_or_default();
            match trim_control::limit(group_id, &pids, bytes) {
                Ok(_) => println!("Capped {app} at {size}"),
                Err(e) => eprintln!("cannot limit: {e}"),
            }
        }
        "freeze" => {
            let app = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if app.is_empty() {
                println!("usage: trim freeze <app>");
                return Ok(());
            }
            let s = fetch("sample").unwrap_or_default();
            let groups = get_groups(&s);
            let group = groups.iter().find(|g| g["name"].as_str() == Some(app));
            let group_id = group.and_then(|g| g["group_id"].as_str()).unwrap_or("");
            let pids: Vec<u32> = group
                .and_then(|g| g["pids"].as_array())
                .map(|p| {
                    p.iter()
                        .filter_map(|v| v.as_u64().map(|x| x as u32))
                        .collect()
                })
                .unwrap_or_default();
            match trim_control::freeze(group_id, &pids) {
                Ok(_) => println!("Froze {app}"),
                Err(e) => eprintln!("cannot freeze: {e}"),
            }
        }
        "protect" | "never-touch" | "unprotect" => {
            let app = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if app.is_empty() {
                println!("usage: trim {cmd} <app>");
                return Ok(());
            }
            let kind = match cmd {
                "protect" => Some("protect"),
                "never-touch" => Some("never"),
                _ => None,
            };
            match trim_core::protected::set_user_entry(app, kind) {
                Ok(()) => match kind {
                    Some(k) => println!("Trim will never touch {app} ({k})."),
                    None => println!("{app} is back to automatic."),
                },
                Err(e) => eprintln!("cannot save protection: {e}"),
            }
        }
        "wake" => {
            let app = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if app.is_empty() {
                println!("usage: trim wake <app>");
                return Ok(());
            }
            let s = fetch("sample").unwrap_or_default();
            let groups = get_groups(&s);
            let group = groups.iter().find(|g| g["name"].as_str() == Some(app));
            let group_id = group.and_then(|g| g["group_id"].as_str()).unwrap_or("");
            match trim_control::resume(group_id) {
                Ok(_) => println!("Woke {app}"),
                Err(e) => eprintln!("cannot wake: {e}"),
            }
        }
        "close" => {
            let app = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if app.is_empty() {
                println!("usage: trim close <app>");
                return Ok(());
            }
            let s = fetch("sample").unwrap_or_default();
            let groups = get_groups(&s);
            let group = groups.iter().find(|g| g["name"].as_str() == Some(app));
            let group_id = group.and_then(|g| g["group_id"].as_str()).unwrap_or("");
            let pids: Vec<u32> = group
                .and_then(|g| g["pids"].as_array())
                .map(|p| {
                    p.iter()
                        .filter_map(|v| v.as_u64().map(|x| x as u32))
                        .collect()
                })
                .unwrap_or_default();
            match trim_control::quit(group_id, pids.first().copied().unwrap_or(0), &pids) {
                Ok(_) => println!("Closed {app}"),
                Err(e) => eprintln!("cannot close: {e}"),
            }
        }
        "events" => {
            trim_core::events::events_stream()?;
        }
        "notify" => {
            let sub = args.get(2).map(|s| s.as_str()).unwrap_or("test");
            match sub {
                "test" => {
                    let id = trim_core::notifications::notify_info(
                        "Trim test",
                        "Notifications are working!",
                    )
                    .map_err(|e| anyhow::anyhow!(e))?;
                    println!("sent notification id: {id}");
                }
                "question" => {
                    let app = args.get(3).map(|s| s.as_str()).unwrap_or("TestApp");
                    let id = trim_core::notifications::notify_question(
                        app,
                        "Memory pressure is high. Limit this app?",
                    )
                    .map_err(|e| anyhow::anyhow!(e))?;
                    println!("sent question id: {id}");
                }
                _ => println!("usage: trim notify [test|question] [app]"),
            }
        }
        "pause" => {
            let dur = args
                .get(2)
                .map(|s| s.parse::<u64>().unwrap_or(3600))
                .unwrap_or(3600);
            if let Some(s) = fetch("pause") {
                println!("paused for {}s: {}", dur, s);
            } else {
                println!("trimd not running");
            }
        }
        "resume" => {
            if let Some(s) = fetch("resume") {
                println!("resumed: {}", s);
            } else {
                println!("trimd not running");
            }
        }
        _ => println!("unknown command: {cmd}"),
    }
    Ok(())
}

// restore_sigpipe at the end
fn restore_sigpipe() {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}
