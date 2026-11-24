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
fn mib(kb: u64) -> f64 { kb as f64 / 1024.0 }

impl State {
    fn update(&mut self) {
        if self.last.elapsed() >= Duration::from_secs(2) {
            self.sample = fetch("sample");
            self.last = Instant::now();
        }
    }
    fn groups(&self) -> Vec<serde_json::Value> {
        self.sample.as_ref().and_then(|s| s["app_groups"].as_array()).map(|v| v.clone()).unwrap_or_default()
    }
}

fn main() -> Result<()> {
    let mut state = State { sample: None, last: Instant::now() };
    let mut terminal = ratatui::init();
    loop {
        state.update();
        let s = state.sample.as_ref();
        let used = s.map(|v| mib(v["mem"]["total_kb"].as_u64().unwrap_or(0) - v["mem"]["available_kb"].as_u64().unwrap_or(0))).unwrap_or(0.0);
        let total = s.map(|v| mib(v["mem"]["total_kb"].as_u64().unwrap_or(0))).unwrap_or(0.0);
        let stall = s.map(|v| v["stall_s"].as_u64().unwrap_or(0)).unwrap_or(0);
        let groups = state.groups();
        let top = groups.iter().take(8);
        let mut lines = vec![Line::from(format!("{:.0} of {:.0} MiB in use, stalls: {}s", used, total, stall))];
        for g in top {
            let name = g["name"].as_str().unwrap_or("").to_string();
            let mb = mib(g["pss_kb"].as_u64().unwrap_or(0));
            lines.push(Line::from(format!("  {} {:.0} MiB", name, mb)));
        }
        let keys = Line::from("j k l f w u / ? q");
        terminal.draw(|frame| {
            let area = frame.area();
            let paragraphs = lines.iter().map(|l| Paragraph::new(l.clone()).block(Block::default().borders(Borders::NONE))).collect::<Vec<_>>();
            // draw lines manually
            for (i, l) in lines.iter().enumerate() {
                frame.render_widget(Paragraph::new(l.clone()), Rect { x: area.x + 1, y: area.y + i as u16, width: area.width, height: 1 });
            }
            frame.render_widget(Paragraph::new(keys).block(Block::default().borders(Borders::TOP)), Rect { x: area.x, y: area.bottom().saturating_sub(2), width: area.width, height: 1 });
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
