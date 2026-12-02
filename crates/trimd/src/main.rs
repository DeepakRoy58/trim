// trimd: daemon. samples on a timer, serves json lines on a unix socket.
use anyhow::Result;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

type Latest = Arc<Mutex<Option<trim_core::model::Sample>>>;

static PAUSED: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    trim_core::crash::mark_start();
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let sock = PathBuf::from(&runtime).join("trim.sock");
    let _ = std::fs::remove_file(&sock);
    let listener = UnixListener::bind(&sock)?;
    tracing::info!("trimd listening on {}", sock.display());

    let latest: Latest = Arc::new(Mutex::new(Option::<trim_core::model::Sample>::None));
    let server_latest = latest.clone();

    // register tray icon
    let tray = trim_core::tray::TrayItem::new();
    if let Err(e) = trim_core::tray::register_tray_sync(&tray) {
        tracing::warn!("failed to register tray: {e}");
    }

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let latest = server_latest.clone();
                    tokio::spawn(async move {
                        serve(stream, latest).await;
                    });
                }
                Err(e) => {
                    tracing::warn!("accept failed: {e}");
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            }
        }
    });

    // adaptive interval: 2s when pressure is not calm, 5s otherwise.
    loop {
        // check if paused
        let is_paused = {
            let mut paused = PAUSED.lock().unwrap();
            if let Some(until) = *paused {
                if Instant::now() < until {
                    true
                } else {
                    *paused = None;
                    false
                }
            } else {
                false
            }
        };
        if is_paused {
            tokio::time::sleep(Duration::from_secs(10)).await;
            continue;
        }

        let calm = trim_core::psi::memory_pressure()
            .map(|(s, _)| s < 10.0)
            .unwrap_or(true);
        let wait = if calm { 5 } else { 2 };
        tokio::time::sleep(Duration::from_secs(wait)).await;
        let s = trim_core::sampler::sample();
        latest.lock().unwrap().replace(s.clone());
        trim_core::blackbox::push(trim_core::blackbox::Sample {
            ts: s.ts_ms,
            used_mb: s.mem.total_kb / 1024 - s.mem.available_kb / 1024,
            pressure_high: s.pressure.some_avg10 > 10.0,
            temp_c: s.cpu.temp_c.unwrap_or(0.0),
            top_names: s
                .app_groups
                .iter()
                .take(5)
                .map(|g| g.name.clone())
                .collect(),
            stall_s: trim_core::psi::stall_seconds(),
            oom: false,
        });
        apply_rules(&s);
    }
}

/// read the rules file and act on it. every action is journaled.
fn apply_rules(sample: &trim_core::model::Sample) {
    let rules = match trim_policy::rules::load() {
        Ok(rules) => rules,
        Err(e) => {
            tracing::warn!("rules file has an error: {e}");
            return;
        }
    };
    if rules.is_empty() {
        // no rules left, but earlier rule actions still need to be released.
        for sentence in trim_control::rules_apply::release_stale(&rules, sample) {
            tracing::info!("{sentence}");
        }
        return;
    }
    for group in &sample.app_groups {
        trim_control::idle::note(&group.name, group.focused);
    }
    for sentence in trim_control::rules_apply::release_stale(&rules, sample) {
        tracing::info!("{sentence}");
    }
    for sentence in trim_control::rules_apply::apply(&rules, sample) {
        tracing::info!("{sentence}");
    }
}

async fn serve(stream: UnixStream, latest: Latest) {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if reader.read_line(&mut line).await.is_err() {
        return;
    }
    let cmd = serde_json::from_str::<serde_json::Value>(line.trim())
        .ok()
        .and_then(|v| v.get("cmd").and_then(|c| c.as_str()).map(|s| s.to_string()))
        .unwrap_or_default();
    let response = match cmd.as_str() {
        "sample" => sample_json(&latest),
        "history" => history_json(),
        "stalls" => stalls_json(),
        "actions" => actions_json(),
        "pause" => pause_json(),
        "resume" => resume_json(),
        "subscribe" => subscribe_json(),
        other => serde_json::json!({"ok": false, "error": format!("unknown command {other}")}),
    };
    let mut stream = reader.into_inner();
    let _ = stream.write_all(format!("{response}\n").as_bytes()).await;
    let _ = stream.flush().await;
}

fn sample_json(latest: &Latest) -> serde_json::Value {
    let sample = {
        let guard = latest.lock().unwrap();
        match guard.clone() {
            Some(s) => s,
            None => trim_core::sampler::sample(),
        }
    };
    let mut value = serde_json::to_value(&sample).unwrap_or(serde_json::Value::Null);
    if let Some(obj) = value.as_object_mut() {
        obj.insert(
            "stall_s".into(),
            serde_json::json!(trim_core::psi::stall_seconds()),
        );
        obj.insert("ok".into(), serde_json::json!(true));
    }
    value
}

fn history_json() -> serde_json::Value {
    serde_json::json!({
        "ok": true,
        "samples": trim_core::blackbox::last(60),
    })
}

fn stalls_json() -> serde_json::Value {
    let pressure = trim_core::psi::memory_pressure();
    serde_json::json!({
        "ok": true,
        "some_avg10": pressure.map(|p| p.0),
        "full_avg10": pressure.map(|p| p.1),
        "stall_s": trim_core::psi::stall_seconds(),
        "cpu_temp_c": trim_core::sampler::read_cpu_temp(),
    })
}

fn actions_json() -> serde_json::Value {
    serde_json::json!({
        "ok": true,
        "actions": trim_core::actions::load(),
    })
}

fn pause_json() -> serde_json::Value {
    let mut paused = PAUSED.lock().unwrap();
    *paused = Some(Instant::now() + Duration::from_secs(3600));
    serde_json::json!({"ok": true, "paused_for_secs": 3600})
}

fn resume_json() -> serde_json::Value {
    let mut paused = PAUSED.lock().unwrap();
    *paused = None;
    serde_json::json!({"ok": true})
}

fn subscribe_json() -> serde_json::Value {
    serde_json::json!({"ok": true, "subscribed": true})
}
