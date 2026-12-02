// trim tui: terminal UI, ratatui, under 8 MiB. reads trimd via socket.
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::prelude::*;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::str::FromStr;
use std::time::{Duration, Instant};

fn fetch(cmd: &str) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut s = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    s.write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes())
        .ok()?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}

fn mib(kb: u64) -> String {
    let m = kb as f64 / 1024.0;
    if m >= 1024.0 {
        format!("{:.2} GiB", m / 1024.0)
    } else {
        format!("{:.0} MiB", m.round())
    }
}

fn pressure_label(p: f64) -> (&'static str, Color) {
    if p < 5.0 {
        ("Calm", Color::Green)
    } else if p < 15.0 {
        ("Rising", Color::Yellow)
    } else {
        ("High", Color::Red)
    }
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    u32::from_str_radix(hex, 16)
        .map(|v| {
            Color::Rgb(
                ((v >> 16) & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                (v & 0xFF) as u8,
            )
        })
        .unwrap_or(Color::DarkGray)
}

struct State {
    sample: Option<serde_json::Value>,
    plan: Option<serde_json::Value>,
    stalls: Option<serde_json::Value>,
    last_sample: Instant,
    last_plan: Instant,
    last_stalls: Instant,
    selected_idx: usize,
    scroll_offset: usize,
}

impl State {
    fn new() -> Self {
        Self {
            sample: None,
            plan: None,
            stalls: None,
            last_sample: Instant::now() - Duration::from_secs(10),
            last_plan: Instant::now() - Duration::from_secs(10),
            last_stalls: Instant::now() - Duration::from_secs(10),
            selected_idx: 0,
            scroll_offset: 0,
        }
    }
    fn update(&mut self) {
        let now = Instant::now();
        if now.duration_since(self.last_sample) >= Duration::from_secs(2) {
            self.sample = fetch("sample");
            self.last_sample = now;
        }
        if now.duration_since(self.last_plan) >= Duration::from_secs(5) {
            self.plan = fetch("plan");
            self.last_plan = now;
        }
        if now.duration_since(self.last_stalls) >= Duration::from_secs(10) {
            self.stalls = fetch("stalls");
            self.last_stalls = now;
        }
    }
    fn groups(&self) -> Vec<serde_json::Value> {
        self.sample
            .as_ref()
            .and_then(|s| s["app_groups"].as_array())
            .map(|v| v.clone())
            .unwrap_or_default()
    }
}

fn draw_memory_bar(
    area: Rect,
    buf: &mut Buffer,
    total_kb: u64,
    available_kb: u64,
    groups: &[serde_json::Value],
) {
    let used = total_kb.saturating_sub(available_kb);
    let scale = area.width as f32 / total_kb.max(1) as f32;
    let mut x = area.x as f32;
    if let Some(f) = groups
        .iter()
        .find(|g| g["focused"].as_bool().unwrap_or(false))
    {
        let w = (f["pss_kb"].as_u64().unwrap_or(0) as f32 * scale).max(1.0);
        buf.set_style(
            Rect::new(x as u16, area.y, w as u16, area.height),
            Style::default().bg(Color::Rgb(0xee, 0x7f, 0x3c)),
        );
        x += w + 1.0;
    }
    for g in groups
        .iter()
        .filter(|g| !g["focused"].as_bool().unwrap_or(false))
    {
        let w = (g["pss_kb"].as_u64().unwrap_or(0) as f32 * scale).max(1.0);
        if w <= 0.0 {
            continue;
        }
        buf.set_style(
            Rect::new(x as u16, area.y, w as u16, area.height),
            Style::default().bg(parse_color(g["color"].as_str().unwrap_or("#888888"))),
        );
        x += w + 1.0;
    }
    let used = total_kb.saturating_sub(available_kb);
    let free = total_kb.saturating_sub(used);
    let free_w = (free as f32 * scale).max(1.0);
    buf.set_style(
        Rect::new(x as u16, area.y, free_w as u16, area.height),
        Style::default().bg(Color::Rgb(0xf7, 0xf8, 0xf8)),
    );
}

fn draw_ui(frame: &mut Frame, state: State) {
    let s = state.sample.as_ref();
    let total_kb = s
        .map(|v| v["mem"]["total_kb"].as_u64().unwrap_or(1))
        .unwrap_or(1);
    let available_kb = s
        .map(|v| v["mem"]["available_kb"].as_u64().unwrap_or(total_kb))
        .unwrap_or(total_kb);
    let used_kb = total_kb.saturating_sub(available_kb);
    let pressure = s
        .map(|v| v["pressure"]["some_avg10"].as_f64().unwrap_or(0.0))
        .unwrap_or(0.0);
    let (pressure_label, _) = pressure_label(pressure);
    let stall_s = s.map(|v| v["stall_s"].as_u64().unwrap_or(0)).unwrap_or(0);
    let cpu = s
        .map(|v| v["cpu"]["usage_percent"].as_f64().unwrap_or(0.0))
        .unwrap_or(0.0);
    let temp = s.map(|v| v["cpu"]["temp_c"].as_f64());

    let groups = state.groups();
    let area = frame.area();
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(16),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(area);

    frame.render_widget(
        Paragraph::new(format!(
            "Trim | {} of {} in use | pressure: {} {:.1}% | stalls: {}s",
            mib(used_kb),
            mib(total_kb),
            pressure_label,
            pressure,
            stall_s
        ))
        .style(
            Style::default()
                .fg(Color::White)
                .bg(Color::Rgb(0x0f, 0x10, 0x11)),
        )
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
        ),
        layout[0],
    );

    let bar_area = layout[1];
    let bar_block = Block::default()
        .borders(Borders::ALL)
        .title("Memory")
        .border_style(Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c)));
    let inner = bar_block.inner(bar_area);
    frame.render_widget(bar_block, bar_area);
    draw_memory_bar(inner, frame.buffer_mut(), total_kb, available_kb, &groups);

    let temp_str = temp
        .flatten()
        .map(|t| format!("{}°C", t.round() as u32))
        .unwrap_or_else(|| "N/A".to_string());
    let stats_text = vec![Line::from(vec![
        Span::styled("Available: ", Style::default().fg(Color::DarkGray)),
        Span::styled(mib(available_kb), Style::default().fg(Color::White)),
        Span::raw("  "),
        Span::styled("CPU: ", Style::default().fg(Color::DarkGray)),
        Span::styled(format!("{:.0}%", cpu), Style::default().fg(Color::White)),
        Span::raw("  "),
        Span::styled("Temp: ", Style::default().fg(Color::DarkGray)),
        Span::styled(temp_str, Style::default().fg(Color::White)),
    ])];
    frame.render_widget(
        Paragraph::new(stats_text).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        layout[2],
    );

    let plan_text = match state.plan.as_ref().and_then(|p| p["actions"].as_array()) {
        Some(a) if !a.is_empty() => {
            let mut l = vec!["If memory gets tight:".to_string()];
            for a in a.iter().take(3) {
                l.push(format!(
                    "  • {} {} — {}",
                    a["action"].as_str().unwrap_or(""),
                    a["target"].as_str().unwrap_or(""),
                    a["reason"].as_str().unwrap_or("")
                ));
            }
            l.join("\n")
        }
        _ => "Nothing needed right now.".to_string(),
    };
    frame.render_widget(
        Paragraph::new(plan_text)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Plan")
                    .border_style(Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            )
            .wrap(Wrap { trim: true }),
        layout[3],
    );

    let groups = state.groups();
    let visible: Vec<_> = groups
        .iter()
        .enumerate()
        .skip(state.scroll_offset)
        .take(12)
        .collect();
    let rows: Vec<Row> = visible
        .iter()
        .map(|(idx, g)| {
            let name = g["name"].as_str().unwrap_or("");
            let kb = g["pss_kb"].as_u64().unwrap_or(0);
            let focused = g["focused"].as_bool().unwrap_or(false);
            let frozen = g["frozen"].as_bool().unwrap_or(false);
            let cap = g["cap_bytes"].as_u64();
            let cpu_pct = g["cpu_percent"].as_f64().unwrap_or(0.0);
            let state_text = if focused {
                "focused"
            } else if frozen {
                "standby"
            } else if cap.is_some() {
                "capped"
            } else {
                "running"
            };
            let selected = visible
                .iter()
                .position(|(i, _)| *i == state.selected_idx)
                .unwrap_or(0)
                == visible.iter().position(|(i, _)| *i == *idx).unwrap_or(0);
            let style = if selected {
                Style::default()
                    .bg(Color::Rgb(0xee, 0x7f, 0x3c))
                    .fg(Color::Black)
            } else {
                Style::default()
            };
            let state_style = if frozen {
                Style::default().fg(Color::Yellow)
            } else if cap.is_some() {
                Style::default().fg(Color::Red)
            } else {
                Style::default()
            };
            Row::new(vec![
                Cell::from(name).style(style),
                Cell::from(if focused {
                    "focused"
                } else if frozen {
                    "standby"
                } else if cap.is_some() {
                    "capped"
                } else {
                    "running"
                })
                .style(state_style),
                Cell::from(mib(kb)).style(style),
                Cell::from(format!("{:.0}%", cpu_pct)).style(style),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(40),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ],
    )
    .header(
        Row::new(vec!["App", "State", "Memory", "CPU%"]).style(
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::Rgb(0xee, 0x7f, 0x3c))
            .fg(Color::Black),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Apps")
            .border_style(Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
    );
    let mut ts = ratatui::widgets::TableState::default()
        .with_selected(Some(state.selected_idx.saturating_sub(state.scroll_offset)));
    frame.render_stateful_widget(table, layout[4], &mut ts);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("j/k", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" move  "),
            Span::styled("l", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" limit  "),
            Span::styled("f", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" freeze  "),
            Span::styled("w", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" wake  "),
            Span::styled("u", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" undo  "),
            Span::styled("/", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" filter  "),
            Span::styled("?", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" help  "),
            Span::styled("q", Style::default().fg(Color::Rgb(0xee, 0x7f, 0x3c))),
            Span::raw(" quit"),
        ]))
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        layout[5],
    );
}

fn main() -> Result<()> {
    let mut state = State::new();
    let mut terminal = ratatui::init();
    terminal.clear()?;

    loop {
        state.update();
        let sample = state.sample.as_ref();
        let total_kb = state
            .sample
            .as_ref()
            .map(|v| v["mem"]["total_kb"].as_u64().unwrap_or(1))
            .unwrap_or(1);
        let available_kb = state
            .sample
            .as_ref()
            .map(|v| v["mem"]["available_kb"].as_u64().unwrap_or(total_kb))
            .unwrap_or(total_kb);
        let used_kb = total_kb.saturating_sub(available_kb);
        let pressure = state
            .sample
            .as_ref()
            .map(|v| v["pressure"]["some_avg10"].as_f64().unwrap_or(0.0))
            .unwrap_or(0.0);
        let (pressure_label, _) = pressure_label(pressure);
        let stall_s = state
            .sample
            .as_ref()
            .map(|v| v["stall_s"].as_u64().unwrap_or(0))
            .unwrap_or(0);
        let cpu = state
            .sample
            .as_ref()
            .map(|v| v["cpu"]["usage_percent"].as_f64().unwrap_or(0.0))
            .unwrap_or(0.0);
        let temp = state.sample.as_ref().map(|v| v["cpu"]["temp_c"].as_f64());

        terminal.draw(|frame| {
            draw_ui(
                frame,
                State {
                    sample: state.sample.clone(),
                    plan: state.plan.clone(),
                    stalls: state.stalls.clone(),
                    last_sample: state.last_sample,
                    last_plan: state.last_plan,
                    last_stalls: state.last_stalls,
                    selected_idx: state.selected_idx,
                    scroll_offset: state.scroll_offset,
                },
            )
        })?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('j') | KeyCode::Down => {
                            if state.selected_idx + 1 < state.groups().len() {
                                state.selected_idx += 1;
                                if state.selected_idx >= state.scroll_offset + 12 {
                                    state.scroll_offset += 1;
                                }
                            }
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            if state.selected_idx > 0 {
                                state.selected_idx -= 1;
                                if state.selected_idx < state.scroll_offset {
                                    state.scroll_offset = state.scroll_offset.saturating_sub(1);
                                }
                            }
                        }
                        KeyCode::Char('l') => {
                            if let Some(g) = state.groups().get(state.selected_idx) {
                                let name = g["name"].as_str().unwrap_or("");
                                let group_id = g["group_id"].as_str().unwrap_or("");
                                let _ = std::process::Command::new("trim")
                                    .args(["limit", group_id, "2GiB"])
                                    .status();
                            }
                        }
                        KeyCode::Char('f') => {
                            if let Some(g) = state.groups().get(state.selected_idx) {
                                let name = g["name"].as_str().unwrap_or("");
                                let group_id = g["group_id"].as_str().unwrap_or("");
                                let _ = std::process::Command::new("trim")
                                    .args(["freeze", group_id])
                                    .status();
                            }
                        }
                        KeyCode::Char('w') => {
                            if let Some(g) = state.groups().get(state.selected_idx) {
                                let group_id = g["group_id"].as_str().unwrap_or("");
                                let _ = std::process::Command::new("trim")
                                    .args(["wake", group_id])
                                    .status();
                            }
                        }
                        KeyCode::Char('u') => {
                            let _ = std::process::Command::new("trim").args(["undo"]).status();
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    ratatui::restore();
    Ok(())
}
