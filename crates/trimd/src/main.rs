// trimd: daemon. json-lines over unix socket.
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
    // minimal json-lines: echo sample on "sample", status on "status"
    let v: serde_json::Value = serde_json::from_str(line).unwrap_or(serde_json::json!({}));
    match v.get("cmd").and_then(|x| x.as_str()).unwrap_or("") {
        "sample" => {
            let s = trim_core::sampler::sample();
            serde_json::to_string(&s).unwrap_or_default()
        }
        "status" => serde_json::json!({"ok":true,"dry_run":dry_run,"name":"trim"}).to_string(),
        _ => serde_json::json!({"error":"unknown cmd"}).to_string(),
    }
}
