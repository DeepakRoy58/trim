use anyhow::Result;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;

static PREV: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    trim_core::crash::mark_start();
    let dry_run = std::env::args().any(|a| a == "--dry-run");
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let sock = PathBuf::from(&runtime).join("trim.sock");
    let _ = std::fs::remove_file(&sock);
    let listener = UnixListener::bind(&sock)?;
    tracing::info!("trimd listening on {} dry_run={}", sock.display(), dry_run);

    // auto mode state + feed
    let feed: Arc<Mutex<Vec<trim_core::feed::Entry>>> = Arc::new(Mutex::new(Vec::new()));
    let feed_clone = feed.clone();
    let history: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let history_clone = history.clone();
    let paused = Arc::new(Mutex::new(false));
    let paused_clone = paused.clone();

    // background auto loop
    tokio::spawn(async move {
        let mut state = trim_core::auto::AutoState::new();
        loop {
            let calm = PREV.lock().unwrap().map(|p| p < 10.0).unwrap_or(true);
            let interval = if *paused_clone.lock().unwrap() { 5 } else if calm { 5 } else { 2 };
            tokio::time::sleep(tokio::time::Duration::from_secs(interval)).await;
            if *paused_clone.lock().unwrap() { continue; }
            let s = trim_core::sampler::sample();
            PREV.lock().unwrap().replace(s.pressure.some_avg10);
            if let Ok(j) = serde_json::to_string(&s) {
                let mut h = history_clone.lock().unwrap();
                h.push(j);
                if h.len() > 300 { h.remove(0); }
            }
            if state.should_squeeze(s.pressure.some_avg10) {
                let entry = trim_core::feed::Entry::new("held background apps so the focused app keeps its memory.".into());
                feed_clone.lock().unwrap().push(entry);
            }
        }
    });

    loop {
        let (stream, _) = listener.accept().await?;
        let feed = feed.clone();
        let paused = paused.clone();
        let history = history.clone();
        tokio::spawn(async move {
            let (r, mut w) = stream.into_split();
            let mut lines = BufReader::new(r).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let resp = handle(&line, dry_run, &feed, &paused, &history);
                let _ = w.write_all(resp.as_bytes()).await;
                let _ = w.write_all(b"\n").await;
            }
        });
    }
}

fn handle(line: &str, dry_run: bool, feed: &Arc<Mutex<Vec<trim_core::feed::Entry>>>, paused: &Arc<Mutex<bool>>, history: &Arc<Mutex<Vec<String>>>) -> String {
    let v: serde_json::Value = serde_json::from_str(line).unwrap_or(serde_json::json!({}));
    let cmd = v.get("cmd").and_then(|x| x.as_str()).unwrap_or("");
    match cmd {
        "sample" => {
            let s = trim_core::sampler::sample();
            serde_json::to_string(&s).unwrap_or_default()
        }
        "history" => {
            let h = history.lock().unwrap();
            serde_json::to_string(&*h).unwrap_or_default()
        }
        "status" => serde_json::json!({"ok":true,"dry_run":dry_run,"name":"trim","paused":*paused.lock().unwrap()}).to_string(),
        "notify" => {
            let title = v.get("title").and_then(|x| x.as_str()).unwrap_or("Trim");
            let body = v.get("body").and_then(|x| x.as_str()).unwrap_or("");
            let _ = std::process::Command::new("notify-send").arg(title).arg(body).status();
            serde_json::json!({"ok":true}).to_string()
        },
        "pause" => { *paused.lock().unwrap() = true; serde_json::json!({"ok":true}).to_string() }
        "resume" => { *paused.lock().unwrap() = false; serde_json::json!({"ok":true}).to_string() }
        "feed" => {
            let f = feed.lock().unwrap();
            serde_json::to_string(&*f).unwrap_or_default()
        }
        "limit" => {
            let app = v.get("app").and_then(|x| x.as_str()).unwrap_or("");
            let mem = v.get("mem_bytes").and_then(|x| x.as_u64()).unwrap_or(0);
            let ops = trim_core::cgroup::plan_limit(app, mem);
            if dry_run { tracing::info!("dry-run limit {:?}", ops); }
            serde_json::json!({"ok":true,"dry_run":dry_run,"ops":ops}).to_string()
        }
        "freeze" => {
            let app = v.get("app").and_then(|x| x.as_str()).unwrap_or("");
            let f = v.get("freeze").and_then(|x| x.as_bool()).unwrap_or(false);
            let op = trim_core::cgroup::plan_freeze(app, f);
            if dry_run { tracing::info!("dry-run freeze {:?}", op); }
            serde_json::json!({"ok":true,"dry_run":dry_run,"op":op}).to_string()
        }
        "release" => {
            let app = v.get("app").and_then(|x| x.as_str()).unwrap_or("");
            let ops = trim_core::cgroup::plan_release(app);
            if dry_run { tracing::info!("dry-run release {:?}", ops); }
            serde_json::json!({"ok":true,"dry_run":dry_run,"ops":ops}).to_string()
        }
        "profiles" => serde_json::json!({"ok":true,"profiles":trim_core::profile::list()}).to_string(),
        "setup_steps" => {
            let steps = trim_core::setup::steps();
            serde_json::json!({"ok":true,"steps":steps.iter().map(|s| serde_json::json!({"id":s.id,"title":s.title})).collect::<Vec<_>>()}).to_string()
        }
        "crash_check" => {
            serde_json::json!({"ok":true,"unclean":trim_core::crash::was_unclean()}).to_string()
        }
        _ => serde_json::json!({"error":"unknown cmd"}).to_string(),
    }
}
