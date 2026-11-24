// trimd: daemon. event loop, no subprocesses when calm.
use anyhow::Result;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::io::AsyncBufReadExt;
use tokio::net::UnixListener;

static PREV: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    trim_core::crash::mark_start();
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let sock = PathBuf::from(&runtime).join("trim.sock");
    let _ = std::fs::remove_file(&sock);
    let listener = UnixListener::bind(&sock)?;
    tracing::info!("trimd listening on {}", sock.display());
    let feed: Arc<Mutex<Vec<trim_core::feed::Entry>>> = Arc::new(Mutex::new(Vec::new()));
    // start sampling; adaptive interval: 2s when pressure not Calm, 5s otherwise
    loop {
        let calm = trim_core::psi::memory_pressure().map(|(s, _)| s < 10.0).unwrap_or(true);
        if calm {
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        } else {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }
        let s = trim_core::sampler::sample();
        PREV.lock().unwrap().replace(s.pressure.some_avg10);
        trim_core::blackbox::push(trim_core::blackbox::Sample {
            ts: s.ts_ms,
            used_mb: s.mem.total_kb / 1024 - s.mem.available_kb / 1024,
            pressure_high: s.pressure.some_avg10 > 10.0,
            temp_c: s.cpu.temp_c.unwrap_or(0.0),
            top_names: s.app_groups.iter().take(5).map(|g| g.name.clone()).collect(),
            stall_s: 0,
            oom: false,
        });
    }
}

fn handle(_line: &str) -> String { serde_json::json!({"ok":true}).to_string() }
