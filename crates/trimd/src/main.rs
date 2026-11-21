use anyhow::Result;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let dry_run = std::env::args().any(|a| a == "--dry-run");
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let sock = PathBuf::from(runtime).join("trim.sock");
    let _ = std::fs::remove_file(&sock);
    let listener = UnixListener::bind(&sock)?;
    tracing::info!("trimd listening on {} dry_run={}", sock.display(), dry_run);
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            let (r, mut w) = stream.into_split();
            let mut lines = BufReader::new(r).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let resp = handle(&line, dry_run);
                let _ = w.write_all(resp.as_bytes()).await;
                let _ = w.write_all(b"\n").await;
            }
        });
    }
}

fn handle(line: &str, dry_run: bool) -> String {
    let v: serde_json::Value = serde_json::from_str(line).unwrap_or(serde_json::json!({}));
    let cmd = v.get("cmd").and_then(|x| x.as_str()).unwrap_or("");
    match cmd {
        "sample" => {
            let s = trim_core::sampler::sample();
            serde_json::to_string(&s).unwrap_or_default()
        }
        "status" => serde_json::json!({"ok":true,"dry_run":dry_run,"name":"trim"}).to_string(),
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
        _ => serde_json::json!({"error":"unknown cmd"}).to_string(),
    }
}
