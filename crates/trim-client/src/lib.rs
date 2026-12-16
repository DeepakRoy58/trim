// trim-client: daemon socket client. talks to trimd over the unix socket.
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

/// Send any command payload and read the reply.
pub fn send(payload: serde_json::Value) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut stream = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    stream.write_all(format!("{payload}\n").as_bytes()).ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}

pub fn fetch(cmd: &str) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut stream = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    stream
        .write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes())
        .ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}
