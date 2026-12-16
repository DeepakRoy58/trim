// trimd: daemon. samples on a timer, serves json lines on a unix socket.
use anyhow::Result;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

type Latest = Arc<Mutex<Option<trim_core::model::Sample>>>;

static PAUSED: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

// Questions for the owner. Asked at most once every five minutes.
static QUESTIONS: std::sync::Mutex<Vec<trim_proto::Question>> = std::sync::Mutex::new(Vec::new());
static NEXT_QUESTION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static LAST_ASKED: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
// notification id -> question id
static QUESTION_BY_NOTIFICATION: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<u32, u64>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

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

    // tray with a real menu; actions arrive on the channel
    let (tray_tx, tray_rx) = std::sync::mpsc::channel::<trim_core::tray::TrayAction>();
    tokio::spawn(async move {
        if let Err(e) = trim_core::tray::register_tray(tray_tx).await {
            tracing::warn!("tray: {e}");
        }
    });

    // notification actions (Freeze it / Not now)
    let (action_tx, mut action_rx) = tokio::sync::mpsc::unbounded_channel::<(u32, String)>();
    tokio::spawn(async move {
        if let Err(e) = trim_core::notifications::listen_actions(action_tx).await {
            tracing::warn!("notification actions: {e}");
        }
    });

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
        // tray menu
        while let Ok(action) = tray_rx.try_recv() {
            use trim_core::tray::TrayAction;
            match action {
                TrayAction::Open => {
                    let _ = std::process::Command::new("trim-window").spawn();
                }
                TrayAction::Pause => {
                    if let Ok(mut paused) = PAUSED.lock() {
                        *paused = Some(Instant::now() + Duration::from_secs(3600));
                    }
                }
                TrayAction::Resume => {
                    if let Ok(mut paused) = PAUSED.lock() {
                        *paused = None;
                    }
                }
                TrayAction::Quit => std::process::exit(0),
            }
        }
        // notification buttons
        while let Ok((notif_id, key)) = action_rx.try_recv() {
            let question_id = QUESTION_BY_NOTIFICATION
                .lock()
                .ok()
                .and_then(|mut map| map.remove(&notif_id));
            if let Some(question_id) = question_id {
                let choice = if key == "freeze" {
                    "Freeze it"
                } else {
                    "Not now"
                };
                let reply = answer_question(question_id, choice);
                tracing::info!("notification answer: {reply}");
            }
        }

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
        maybe_ask(&s);
    }
}

/// Ask one question when memory is tight and an ordinary app can be trimmed.
fn maybe_ask(sample: &trim_core::model::Sample) {
    let owner = trim_core::settings::OwnerSettings::load();
    if !owner.acts() {
        return;
    }
    if sample.pressure.some_avg10 < owner.threshold_pct as f64 {
        return;
    }
    let mut last = match LAST_ASKED.lock() {
        Ok(l) => l,
        Err(_) => return,
    };
    if last.map(|t| t.elapsed().as_secs() < 300).unwrap_or(false) {
        return;
    }
    let candidate = sample
        .app_groups
        .iter()
        .filter(|g| !g.focused && !g.protected)
        .max_by_key(|g| g.pss_kb);
    let Some(app) = candidate else { return };
    if app.pss_kb < 200 * 1024 {
        return;
    }
    // act directly when the owner chose automatic
    if !owner.asks() && !app.pids.is_empty() {
        match trim_control::freeze(&app.name, &app.pids) {
            Ok(()) => tracing::info!("Froze {} automatically", app.name),
            Err(e) => tracing::warn!("could not freeze {}: {e}", app.name),
        }
        *last = Some(Instant::now());
        return;
    }
    let id = NEXT_QUESTION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let question = trim_proto::Question {
        id,
        app: app.name.clone(),
        text: format!(
            "Memory pressure is high. Freeze {} ({} MiB) to free memory?",
            app.name,
            app.pss_kb / 1024
        ),
        options: vec!["Freeze it".into(), "Not now".into()],
    };
    if let Ok(mut queue) = QUESTIONS.lock() {
        queue.push(question.clone());
    }
    *last = Some(Instant::now());
    // also as a desktop notification with buttons
    tokio::spawn(async move {
        let notif = trim_core::notifications::Notification::new(
            &format!("Trim asks about {}", question.app),
            &question.text,
        )
        .with_actions(vec![
            ("freeze".into(), "Freeze it".into()),
            ("ignore".into(), "Not now".into()),
        ])
        .with_timeout(30000);
        if let Ok(id) = trim_core::notifications::notify(&notif).await {
            if let Ok(mut map) = QUESTION_BY_NOTIFICATION.lock() {
                map.insert(id, question.id);
            }
        }
    });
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
    let payload = serde_json::from_str::<serde_json::Value>(line.trim()).unwrap_or_default();
    let cmd = payload
        .get("cmd")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();
    let response = match cmd.as_str() {
        "sample" => sample_json(&latest),
        "history" => history_json(),
        "stalls" => stalls_json(),
        "actions" => actions_json(),
        "pause" => pause_json(),
        "resume" => resume_json(),
        "subscribe" => subscribe_json(),
        "questions" => questions_json(),
        "answer" => answer_json(&latest, &payload),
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

fn questions_json() -> serde_json::Value {
    let queue = QUESTIONS.lock().map(|q| q.clone()).unwrap_or_default();
    serde_json::json!({"questions": queue})
}

/// Answer a question: act on the app or drop it.
fn answer_question(id: u64, choice: &str) -> serde_json::Value {
    let question = {
        let mut queue = match QUESTIONS.lock() {
            Ok(q) => q,
            Err(_) => return serde_json::json!({"ok": false, "error": "queue busy"}),
        };
        let found = queue.iter().position(|q| q.id == id);
        found.map(|i| queue.remove(i))
    };
    let Some(question) = question else {
        return serde_json::json!({"ok": true, "note": "already gone"});
    };
    if !choice.to_lowercase().contains("freeze") {
        return serde_json::json!({"ok": true, "note": "left alone"});
    }
    let pids: Vec<u32> = trim_core::sampler::sample()
        .app_groups
        .iter()
        .find(|g| g.name == question.app)
        .map(|g| g.pids.clone())
        .unwrap_or_default();
    match trim_control::freeze(&question.app, &pids) {
        Ok(()) => serde_json::json!({"ok": true, "did": format!("Froze {}", question.app)}),
        Err(e) => serde_json::json!({"ok": false, "error": e}),
    }
}

fn answer_json(_latest: &Latest, payload: &serde_json::Value) -> serde_json::Value {
    let id = payload.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
    let choice = payload.get("choice").and_then(|v| v.as_str()).unwrap_or("");
    answer_question(id, choice)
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
