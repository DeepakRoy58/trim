// trim tui: terminal UI, ratatui, under 8 MiB. reads trimd via socket.
use anyhow::Result;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

fn fetch(cmd: &str) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut s = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    s.write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes()).ok()?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}

struct State { sample: Option<serde_json::Value>, last: Instant }
fn used_mib(s: &serde_json::Value) -> u64 { s["mem"]["total_kb"].as_u64().unwrap_or(0) - s["mem"]["available_kb"].as_u64().unwrap_or(0) }

impl State {
    fn update(&mut self) {
        if self.last.elapsed() >= Duration::from_secs(2) {
            self.sample = fetch("sample");
            self.last = Instant::now();
        }
    }
}

fn main() -> Result<()> {
    let mut state = State { sample: None, last: Instant::now() };
    let mut terminal = ratatui::init();
    loop {
        state.update();
        terminal.draw(|frame| {
            let area = frame.area();
            let s = state.sample.as_ref();
            let text = if let Some(s) = s {
                format!("{} of {} MiB in use", used_mib(s), s["mem"]["total_kb"].as_u64().unwrap_or(0) / 1024)
            } else { "reading".into() };
            let stall = s.map(|v| v["stall_s"].as_u64().unwrap_or(0)).unwrap_or(0);
            frame.render_widget(Paragraph::new(text).block(Block::default().title("Trim").borders(Borders::ALL)), area);
            let _ = stall;
        })?;
        if crossterm::event::poll(Duration::from_millis(500))? {
            if let crossterm::event::Event::Key(k) = crossterm::event::read()? {
                if k.code == crossterm::event::KeyCode::Char('q') { break; }
            }
        }
    }
    ratatui::restore();
    Ok(())
}
