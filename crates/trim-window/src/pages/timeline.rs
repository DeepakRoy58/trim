// Timeline: stall strip, stacked per-app memory and action markers on one
// x axis and one coordinate system. Input is a compact point history, never
// the full daemon samples, so memory stays flat.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use serde_json::Value;

use super::mib;
use crate::theme::Theme;
use crate::ui::RowActionState;

const GUTTER: f32 = 56.0;
const RIGHT: f32 = 8.0;

/// One timeline sample: timestamp, memory numbers and per-app sizes only.
#[derive(Clone, Default)]
pub struct Point {
    pub ts: f64,
    pub used_kb: f64,
    pub stall_s: f64,
    pub apps: Vec<(String, u64)>,
}

impl Point {
    /// From a live daemon sample (ts_ms, mem, app_groups).
    pub fn from_sample(sample: &Value) -> Self {
        let total = sample["mem"]["total_kb"].as_u64().unwrap_or(0);
        let avail = sample["mem"]["available_kb"].as_u64().unwrap_or(total);
        let used = match sample["mem"]["total_kb"].as_u64() {
            Some(_) => (total.saturating_sub(avail)) as f64,
            None => sample["used_mb"].as_f64().unwrap_or(0.0) * 1024.0,
        };
        let apps = sample["app_groups"]
            .as_array()
            .map(|groups| {
                groups
                    .iter()
                    .filter_map(|g| {
                        Some((
                            g["name"].as_str()?.to_string(),
                            g["pss_kb"].as_u64().unwrap_or(0),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            ts: sample["ts_ms"]
                .as_f64()
                .or_else(|| sample["ts"].as_f64())
                .unwrap_or(0.0),
            used_kb: used,
            stall_s: sample["stall_s"].as_f64().unwrap_or(0.0),
            apps,
        }
    }

    /// From an on-disk history entry (ts, used_mb, no app groups).
    pub fn from_history(sample: &Value) -> Self {
        Self {
            ts: sample["ts"]
                .as_f64()
                .or_else(|| sample["ts_ms"].as_f64())
                .unwrap_or(0.0),
            used_kb: sample["used_mb"].as_f64().unwrap_or(0.0) * 1024.0,
            stall_s: sample["stall_s"].as_f64().unwrap_or(0.0),
            apps: Vec::new(),
        }
    }
}

struct Plot {
    rect: Rect,
    min_x: f64,
    max_x: f64,
}

impl Plot {
    fn x(&self, t: f64) -> f32 {
        let span = (self.max_x - self.min_x).max(1.0);
        self.rect.min.x + ((t - self.min_x) / span) as f32 * self.rect.width()
    }

    fn y(&self, v: f64, max: f64) -> f32 {
        self.rect.max.y - (v / max.max(1.0)) as f32 * self.rect.height()
    }
}

pub fn timeline(
    ui: &mut Ui,
    live: &[Point],
    history: &[Value],
    journal: &[trim_core::journal::Entry],
    theme: &Theme,
    state: &mut RowActionState,
) {
    // prefer what this window recorded itself, fall back to the daemon totals
    let points: Vec<Point> = if live.len() >= 2 {
        live.to_vec()
    } else {
        history.iter().map(Point::from_history).collect()
    };
    let samples: Vec<&Point> = points.iter().filter(|p| p.ts > 0.0).collect();
    if samples.len() < 2 {
        ui.label(
            RichText::new("The black box is still filling up.")
                .size(14.0)
                .color(theme.muted),
        );
        return;
    }

    let data_min = samples.first().unwrap().ts;
    let data_max = samples.last().unwrap().ts.max(data_min + 1.0);
    let (min_x, max_x) = state
        .timeline_range
        .map(|(a, b)| (a.max(data_min), b.min(data_max)))
        .unwrap_or((data_min, data_max));
    range_chips(ui, data_min, data_max, state, theme);
    ui.add_space(8.0);

    caption(ui, "Stalls per minute", theme);
    stalls(ui, &samples, min_x, max_x, theme);
    ui.add_space(16.0);
    let series_names = app_series(&samples).len();
    caption(
        ui,
        if series_names == 0 {
            "Memory in use"
        } else {
            "Memory by app"
        },
        theme,
    );
    stacked_memory(ui, &samples, min_x, max_x, theme, state);
    ui.add_space(12.0);
    if !journal.is_empty() {
        caption(ui, "Trim actions", theme);
    }
    markers(ui, journal, min_x, max_x, theme);
    ui.add_space(12.0);
    legend(ui, &samples, theme);
}

fn range_chips(
    ui: &mut Ui,
    data_min: f64,
    data_max: f64,
    state: &mut RowActionState,
    theme: &Theme,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (label, secs) in [
            ("5 min", 300.0_f64),
            ("15 min", 900.0),
            ("1 hour", 3600.0),
            ("6 hours", 21600.0),
            ("24 hours", 86400.0),
            ("7 days", 604800.0),
        ] {
            // exact rectangle, so every chip is the same width
            let (rect, response) = ui.allocate_exact_size(egui::vec2(88.0, 24.0), Sense::click());
            let bg = if response.hovered() {
                theme.hover
            } else {
                theme.raised
            };
            ui.painter().rect_filled(rect, 6.0, bg);
            ui.painter().rect_stroke(
                rect,
                6.0,
                Stroke::new(1.0, theme.line),
                egui::StrokeKind::Middle,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(13.0),
                theme.muted,
            );
            if response.clicked() {
                let width = (secs * 1000.0).min(data_max - data_min);
                state.timeline_range = Some((data_max - width, data_max));
            }
        }
        if state.timeline_range.is_some() {
            let (rect, response) = ui.allocate_exact_size(egui::vec2(96.0, 24.0), Sense::click());
            let bg = if response.hovered() {
                theme.hover
            } else {
                theme.raised
            };
            ui.painter().rect_filled(rect, 6.0, bg);
            ui.painter().rect_stroke(
                rect,
                6.0,
                Stroke::new(1.0, theme.line),
                egui::StrokeKind::Middle,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Back to live",
                FontId::proportional(13.0),
                theme.text,
            );
            if response.clicked() {
                state.timeline_range = None;
            }
        }
    });
}

/// Ctrl+wheel zooms around the pointer, drag pans, double click resets.
fn handle_view_input(
    response: &egui::Response,
    plot: Rect,
    data_min: f64,
    data_max: f64,
    state: &mut RowActionState,
) {
    if response.double_clicked() {
        state.timeline_range = None;
        return;
    }
    let (mut a, mut b) = state.timeline_range.unwrap_or((data_min, data_max));
    let cur_span = b - a;
    let min_span = 60_000.0;
    let max_span = data_max - data_min;

    let ctrl = response.ctx.input(|i| i.modifiers.ctrl);
    let scroll = response.ctx.input(|i| i.smooth_scroll_delta.y);
    if response.hovered() && ctrl && scroll.abs() > 0.1 {
        if let Some(p) = response.hover_pos() {
            let frac = ((p.x - plot.min.x) / plot.width()).clamp(0.0, 1.0) as f64;
            let anchor = a + frac * cur_span;
            let factor = if scroll > 0.0 { 0.8 } else { 1.25 };
            let new_span = (cur_span * factor).clamp(min_span, max_span);
            a = anchor - frac * new_span;
            b = a + new_span;
            state.timeline_range = Some((a, b));
            return;
        }
    }
    let drag = response.drag_delta().x as f64;
    if drag.abs() > 0.0 {
        let shift = -drag / plot.width() as f64 * cur_span;
        a += shift;
        b += shift;
        state.timeline_range = Some((a, b));
    }
    if let Some((a, b)) = state.timeline_range {
        let span = b - a;
        let clamped_a = a.clamp(data_min, (data_max - span).max(data_min));
        if clamped_a != a {
            state.timeline_range = Some((clamped_a, clamped_a + span));
        }
    }
}

fn caption(ui: &mut Ui, text: &str, theme: &Theme) {
    ui.add_space(2.0);
    ui.label(RichText::new(text).size(13.0).color(theme.muted));
    ui.add_space(2.0);
}

fn card(ui: &mut Ui, height: f32, theme: &Theme) -> (Rect, Rect) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, theme.raised);
    ui.painter().rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme.line),
        egui::StrokeKind::Middle,
    );
    let plot = Rect::from_min_max(
        egui::pos2(rect.min.x + GUTTER, rect.min.y + 10.0),
        egui::pos2(rect.max.x - RIGHT, rect.max.y - 10.0),
    );
    (rect, plot)
}

fn stalls(ui: &mut Ui, samples: &[&Point], min_x: f64, max_x: f64, theme: &Theme) {
    let (rect, plot) = card(ui, 60.0, theme);
    let painter = ui.painter_at(rect);
    let max_y = samples.iter().map(|p| p.stall_s).fold(1.0_f64, f64::max);
    let plot = Plot {
        rect: plot,
        min_x,
        max_x,
    };

    // baseline
    painter.line_segment(
        [plot.rect.left_bottom(), plot.rect.right_bottom()],
        Stroke::new(1.0, theme.line),
    );
    // one bar per sample, warn color when it matters
    let n = samples.len() as f32;
    let bar_w = (plot.rect.width() / n - 1.0).max(1.0);
    for sample in samples {
        if sample.stall_s <= 0.0 {
            continue;
        }
        let x = plot.x(sample.ts);
        let h = (sample.stall_s / max_y) as f32 * plot.rect.height();
        let color = if sample.stall_s > 1.5 {
            theme.warning
        } else {
            theme.muted
        };
        painter.rect_filled(
            Rect::from_min_size(
                egui::pos2(x - bar_w / 2.0, plot.rect.max.y - h),
                Vec2::new(bar_w, h),
            ),
            1.0,
            color,
        );
    }
    painter.text(
        egui::pos2(rect.min.x + 8.0, plot.rect.min.y + 2.0),
        Align2::LEFT_TOP,
        format!("{max_y:.1} s"),
        FontId::proportional(13.0),
        theme.muted,
    );
}

fn app_series(samples: &[&Point]) -> Vec<(String, Vec<f64>, egui::Color32)> {
    let mut latest: Vec<(String, u64)> = samples.last().map(|p| p.apps.clone()).unwrap_or_default();
    latest.sort_by_key(|(_, kb)| std::cmp::Reverse(*kb));
    latest.truncate(8);
    let mut out = Vec::new();
    for (idx, (name, _)) in latest.iter().enumerate() {
        let series: Vec<f64> = samples
            .iter()
            .map(|p| {
                p.apps
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, kb)| *kb as f64)
                    .unwrap_or(0.0)
            })
            .collect();
        let color = crate::theme::APP_COLORS_DARK[idx % crate::theme::APP_COLORS_DARK.len()];
        out.push((name.clone(), series, color));
    }
    out
}

fn stacked_memory(
    ui: &mut Ui,
    samples: &[&Point],
    min_x: f64,
    max_x: f64,
    theme: &Theme,
    state: &mut RowActionState,
) {
    let (rect, plot_rect) = card(ui, 240.0, theme);
    let response = ui.interact(
        rect,
        ui.auto_id_with("timeline-plot"),
        Sense::click_and_drag(),
    );
    let data_min = samples.first().map(|p| p.ts).unwrap_or(0.0);
    let data_max = samples.last().map(|p| p.ts).unwrap_or(1.0);
    handle_view_input(&response, plot_rect, data_min, data_max, state);
    // wipe the chart in when the page opens
    let started = *state
        .timeline_start
        .get_or_insert_with(std::time::Instant::now);
    let reveal = crate::motion::soft(started.elapsed().as_secs_f32() / 0.6);
    if reveal < 1.0 {
        ui.ctx().request_repaint();
    }
    let painter = ui.painter_at(plot_rect).with_clip_rect(Rect::from_min_max(
        plot_rect.min,
        egui::pos2(
            plot_rect.min.x + plot_rect.width() * reveal,
            plot_rect.max.y,
        ),
    ));

    let total_kb = samples.iter().map(|p| p.used_kb).fold(1.0_f64, f64::max);
    let plot = Plot {
        rect: plot_rect,
        min_x,
        max_x,
    };

    let series = app_series(samples);
    let mut cumulative = vec![0.0_f64; samples.len()];

    for (name, values, color) in &series {
        if state.expanded.contains(&format!("hidden:{name}")) {
            continue;
        }
        for i in 0..samples.len().saturating_sub(1) {
            let x0 = plot.x(samples[i].ts);
            let x1 = plot.x(samples[i + 1].ts);
            let b0 = cumulative[i];
            let b1 = cumulative[i + 1];
            let t0 = b0 + values[i];
            let t1 = b1 + values[i + 1];
            let quad = vec![
                egui::pos2(x0, plot.y(b0, total_kb)),
                egui::pos2(x1, plot.y(b1, total_kb)),
                egui::pos2(x1, plot.y(t1, total_kb)),
                egui::pos2(x0, plot.y(t0, total_kb)),
            ];
            painter.add(egui::Shape::convex_polygon(quad, *color, Stroke::NONE));
        }
        for i in 0..samples.len() {
            cumulative[i] += values[i];
        }
    }

    // system band: used minus apps
    for i in 0..samples.len().saturating_sub(1) {
        let x0 = plot.x(samples[i].ts);
        let x1 = plot.x(samples[i + 1].ts);
        let b0 = cumulative[i];
        let b1 = cumulative[i + 1];
        let t0 = samples[i].used_kb.max(b0);
        let t1 = samples[i + 1].used_kb.max(b1);
        let quad = vec![
            egui::pos2(x0, plot.y(b0, total_kb)),
            egui::pos2(x1, plot.y(b1, total_kb)),
            egui::pos2(x1, plot.y(t1, total_kb)),
            egui::pos2(x0, plot.y(t0, total_kb)),
        ];
        painter.add(egui::Shape::convex_polygon(
            quad,
            theme.system_segment,
            Stroke::NONE,
        ));
    }

    // y axis
    for frac in [0.0, 0.5, 1.0] {
        let value = total_kb * frac;
        let y = plot.y(value, total_kb);
        painter.line_segment(
            [
                egui::pos2(plot_rect.min.x, y),
                egui::pos2(plot_rect.max.x, y),
            ],
            Stroke::new(1.0, theme.line),
        );
        painter.text(
            egui::pos2(rect.min.x + 8.0, y),
            Align2::LEFT_CENTER,
            mib(value as u64),
            FontId::proportional(13.0),
            theme.muted,
        );
    }

    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Image,
            true,
            format!(
                "memory timeline, {} samples, latest {}",
                samples.len(),
                mib(samples.last().map(|p| p.used_kb as u64).unwrap_or(0))
            ),
        )
    });

    // crosshair snapped to the nearest sample
    if let Some(pointer) = ui.ctx().pointer_latest_pos() {
        if plot_rect.contains(pointer) {
            let mut best = 0;
            let mut best_d = f32::MAX;
            for (i, p) in samples.iter().enumerate() {
                let d = (plot.x(p.ts) - pointer.x).abs();
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            let sample = samples[best];
            let x = plot.x(sample.ts);
            painter.line_segment(
                [
                    egui::pos2(x, plot_rect.min.y),
                    egui::pos2(x, plot_rect.max.y),
                ],
                Stroke::new(1.0, theme.muted),
            );
            let lines = tooltip_lines(sample, &series, best);
            draw_tooltip(&painter, plot_rect, pointer, &lines, theme);
        }
    }
}

fn tooltip_lines(
    sample: &Point,
    series: &[(String, Vec<f64>, egui::Color32)],
    idx: usize,
) -> Vec<String> {
    let mut lines = Vec::new();
    let time = chrono::DateTime::from_timestamp_millis(sample.ts as i64)
        .map(|d| d.format("%H:%M:%S").to_string())
        .unwrap_or_default();
    lines.push(time);
    lines.push(format!("Total {}", mib(sample.used_kb as u64)));
    for (name, values, _) in series {
        if values[idx] > 0.0 {
            lines.push(format!("{name} {}", mib(values[idx] as u64)));
        }
    }
    lines
}

fn draw_tooltip(
    painter: &egui::Painter,
    plot: Rect,
    pointer: egui::Pos2,
    lines: &[String],
    theme: &Theme,
) {
    let font = FontId::monospace(13.0);
    let widths: Vec<f32> = lines
        .iter()
        .map(|l| {
            painter
                .layout_no_wrap(l.clone(), font.clone(), theme.text)
                .size()
                .x
        })
        .collect();
    let w = widths.iter().fold(0.0_f32, |a, b| a.max(*b)) + 20.0;
    let h = lines.len() as f32 * 18.0 + 12.0;
    let mut pos = egui::pos2(pointer.x + 12.0, pointer.y + 12.0);
    if pos.x + w > plot.max.x {
        pos.x = pointer.x - w - 12.0;
    }
    if pos.y + h > plot.max.y {
        pos.y = pointer.y - h - 12.0;
    }
    let tooltip = Rect::from_min_size(pos, Vec2::new(w, h));
    painter.rect_filled(tooltip, 8.0, theme.ground);
    painter.rect_stroke(
        tooltip,
        8.0,
        Stroke::new(1.0, theme.line),
        egui::StrokeKind::Middle,
    );
    for (i, line) in lines.iter().enumerate() {
        painter.text(
            egui::pos2(tooltip.min.x + 10.0, tooltip.min.y + 6.0 + i as f32 * 18.0),
            Align2::LEFT_TOP,
            line,
            font.clone(),
            theme.text,
        );
    }
}

fn markers(
    ui: &mut Ui,
    journal: &[trim_core::journal::Entry],
    min_x: f64,
    max_x: f64,
    theme: &Theme,
) {
    if journal.is_empty() {
        return;
    }
    let (rect, plot_rect) = card(ui, 32.0, theme);
    let painter = ui.painter_at(rect);
    let plot = Plot {
        rect: plot_rect,
        min_x,
        max_x,
    };
    for entry in journal {
        let t = (entry.ts as f64) * 1000.0;
        if t < min_x || t > max_x {
            continue;
        }
        let color = match entry.kind.as_str() {
            "limit" | "rule-limit" => theme.warning,
            "freeze" | "rule-freeze" => theme.danger,
            "release" => theme.success,
            _ => theme.muted,
        };
        let x = plot.x(t);
        painter.rect_filled(
            Rect::from_center_size(egui::pos2(x, plot_rect.center().y), Vec2::new(4.0, 12.0)),
            1.0,
            color,
        );
    }
}

fn legend(ui: &mut Ui, samples: &[&Point], theme: &Theme) {
    ui.label(
        RichText::new("Apps in timeline")
            .size(13.0)
            .strong()
            .color(theme.muted),
    );
    ui.add_space(4.0);
    let series = app_series(samples);
    if series.is_empty() {
        ui.label(
            RichText::new("The history stores totals only, so no per-app layers yet.")
                .size(13.0)
                .color(theme.muted),
        );
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (name, values, color) in &series {
            let latest = values.last().copied().unwrap_or(0.0);
            egui::Frame::default()
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // the name itself carries the series color: no square dots
                        ui.label(RichText::new(name).size(13.0).color(*color));
                        ui.label(
                            RichText::new(mib(latest as u64))
                                .size(13.0)
                                .monospace()
                                .color(theme.muted),
                        );
                    });
                });
        }
    });
}
