// events: JSON line stream for scripts
use anyhow::Result;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub fn events_stream() -> Result<()> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut stream = UnixStream::connect(format!("{runtime}/trim.sock"))?;

    // Subscribe to events
    stream.write_all(b"{\"cmd\":\"subscribe\"}\n")?;

    let mut buf = String::new();
    let mut reader = std::io::BufReader::new(stream);

    loop {
        buf.clear();
        let bytes = reader.read_line(&mut buf)?;
        if bytes == 0 {
            break;
        }
        let line = buf.trim();
        if !line.is_empty() {
            println!("{line}");
        }
    }
    Ok(())
}

pub fn fetch_event(cmd: &str) -> Option<Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut stream = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    stream
        .write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes())
        .ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fetch_event() {
        // Requires running trimd
    }
}
