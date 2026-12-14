// Timeline: stall strip, stacked per-app memory and action markers on one
// x axis and one coordinate system.

use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use serde_json::Value;

use super::{draw_text, mib};
use crate::theme::Theme;
use crate::ui::RowActionState;

const GUTTER: f32 = 56.0;
const RIGHT: f32 = 8.0;

/// Live daemon samples use ts_ms, the on-disk history uses ts.
fn ts_of(sample: &Value) -> f64 {
    sample["ts"]
        .as_f64()
        .or_else(|| sample["ts_ms"].as_f64())
        .unwrap_or(0.0)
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
    history: &[Value],
    journal: &[trim_core::journal::Entry],
    theme: &Theme,
    state: &mut RowActionState,
) {
    let samples: Vec<&Value> = history
        .iter()
        .filter(|s| s["ts"].as_f64().is_some() || s["ts_ms"].as_f64().is_some())
        .collect();
    if samples.len() < 2 {
        ui.label(
            RichText::new("The black box is still filling up.")
                .size(14.0)
                .color(theme.muted),
        );
        return;
    }

    let data_min = ts_of(samples.first().unwrap());
    let data_max = ts_of(samples.last().unwrap()).max(data_min + 1.0);
    let (min_x, max_x) = state
        .timeline_range
        .map(|(a, b)| (a.max(data_min), b.min(data_max)))
        .unwrap_or((data_min, data_max));
    range_chips(ui, data_min, data_max, state, theme);
    ui.add_space(8.0);

    stalls(ui, &samples, min_x, max_x, theme);
    ui.add_space(16.0);
    stacked_memory(ui, &samples, min_x, max_x, theme, state);
    ui.add_space(12.0);
    markers(ui, journal, min_x, max_x, theme);
    ui.add_space(12.0);
    legend(ui, &samples, theme, state);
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
        let span = (data_max - data_min).max(1.0);
        for (label, secs) in [
            ("5 min", 300.0),
            ("15 min", 900.0),
            ("1 hour", 3600.0),
            ("6 hours", 21600.0),
            ("24 hours", 86400.0),
            ("7 days", 604800.0),
        ] {
            let selected = state
                .timeline_range
                .map(|(_, b)| (b - (b - span.min(secs * 1000.0))).is_finite())
                .unwrap_or(false);
            let _ = selected;
            let chip = egui::Button::new(egui::RichText::new(label).size(13.0).color(theme.muted))
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(6));
            if ui.add_sized([64.0, 24.0], chip).clicked() {
                let width = (secs * 1000.0).min(data_max - data_min);
                state.timeline_range = Some((data_max - width, data_max));
            }
        }
        if state.timeline_range.is_some() {
            let live = egui::Button::new(
                egui::RichText::new("Back to live")
                    .size(13.0)
                    .color(theme.text),
            )
            .fill(theme.hover)
            .stroke(Stroke::new(1.0, theme.line))
            .corner_radius(egui::CornerRadius::same(6));
            if ui.add_sized([96.0, 24.0], live).clicked() {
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
    // clamp panning to the data
    if let Some((a, b)) = state.timeline_range {
        let span = b - a;
        let clamped_a = a.clamp(data_min, (data_max - span).max(data_min));
        if clamped_a != a {
            state.timeline_range = Some((clamped_a, clamped_a + span));
        }
    }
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

fn stalls(ui: &mut Ui, samples: &[&Value], min_x: f64, max_x: f64, theme: &Theme) {
    let (rect, plot) = card(ui, 60.0, theme);
    let painter = ui.painter_at(rect);
    let max_y = samples
        .iter()
        .map(|s| s["stall_s"].as_f64().unwrap_or(0.0))
        .fold(1.0_f64, f64::max);
    let plot = Plot {
        rect: plot,
        min_x,
        max_x,
    };

    let points: Vec<egui::Pos2> = samples
        .iter()
        .map(|s| {
            let t = ts_of(s);
            egui::pos2(
                plot.x(t),
                plot.y(s["stall_s"].as_f64().unwrap_or(0.0), max_y),
            )
        })
        .collect();
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], Stroke::new(1.5, theme.warning));
    }
    painter.text(
        egui::pos2(rect.min.x + 8.0, plot.rect.min.y),
        Align2::LEFT_TOP,
        format!("{max_y:.0} s"),
        FontId::proportional(13.0),
        theme.muted,
    );
    painter.text(
        plot.rect.left_top(),
        Align2::LEFT_BOTTOM,
        "Stalls per minute",
        FontId::proportional(13.0),
        theme.muted,
    );
}

fn app_series(samples: &[&Value]) -> Vec<(String, Vec<f64>, Color32)> {
    // names by latest sample, ordered by size
    let mut latest: Vec<(String, u64)> = Vec::new();
    if let Some(last) = samples.last() {
        if let Some(groups) = last["app_groups"].as_array() {
            for g in groups {
                latest.push((
                    g["name"].as_str().unwrap_or("?").to_string(),
                    g["pss_kb"].as_u64().unwrap_or(0),
                ));
            }
        }
    }
    latest.sort_by_key(|(_, kb)| std::cmp::Reverse(*kb));
    latest.truncate(8);
    let mut out = Vec::new();
    for (idx, (name, _)) in latest.iter().enumerate() {
        let series: Vec<f64> = samples
            .iter()
            .map(|s| {
                s["app_groups"]
                    .as_array()
                    .and_then(|groups| {
                        groups
                            .iter()
                            .find(|g| g["name"].as_str() == Some(name.as_str()))
                            .and_then(|g| g["pss_kb"].as_u64())
                    })
                    .unwrap_or(0) as f64
            })
            .collect();
        let color = crate::theme::APP_COLORS_DARK[idx % crate::theme::APP_COLORS_DARK.len()];
        out.push((name.clone(), series, color));
    }
    out
}

fn stacked_memory(
    ui: &mut Ui,
    samples: &[&Value],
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
    let data_min = samples.first().map(|s| ts_of(s)).unwrap_or(0.0);
    let data_max = samples.last().map(|s| ts_of(s)).unwrap_or(1.0);
    handle_view_input(&response, plot_rect, data_min, data_max, state);
    let painter = ui.painter_at(plot_rect);
    // history samples may carry only used_mb (black box); the live fields are
    // used when present
    let total_kb = samples
        .iter()
        .filter_map(|s| s["mem"]["total_kb"].as_u64())
        .next()
        .map(|t| t as f64)
        .unwrap_or_else(|| {
            samples
                .iter()
                .map(|s| s["used_mb"].as_f64().unwrap_or(0.0) * 1024.0)
                .fold(1.0, f64::max)
        });
    let plot = Plot {
        rect: plot_rect,
        min_x,
        max_x,
    };

    let series = app_series(samples);
    let mut cumulative = vec![0.0_f64; samples.len()];
    // used memory: live fields when present, otherwise the black box total
    let used: Vec<f64> = samples
        .iter()
        .map(|s| match s["mem"]["total_kb"].as_u64() {
            Some(total) => {
                let avail = s["mem"]["available_kb"].as_u64().unwrap_or(total);
                (total - avail) as f64
            }
            None => s["used_mb"].as_f64().unwrap_or(0.0) * 1024.0,
        })
        .collect();

    for (name, values, color) in &series {
        if state.expanded.contains(&format!("hidden:{name}")) {
            continue;
        }
        for i in 0..samples.len().saturating_sub(1) {
            let x0 = plot.x(ts_of(samples[i]));
            let x1 = plot.x(ts_of(samples[i + 1]));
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
    // system band: used minus apps. when the history has no per-app groups
    // this is the whole used area, which is still real data
    let sys_color = theme.system_segment;
    for i in 0..samples.len().saturating_sub(1) {
        let x0 = plot.x(ts_of(samples[i]));
        let x1 = plot.x(ts_of(samples[i + 1]));
        let b0 = cumulative[i];
        let b1 = cumulative[i + 1];
        let t0 = used[i].max(b0);
        let t1 = used[i + 1].max(b1);
        let quad = vec![
            egui::pos2(x0, plot.y(b0, total_kb)),
            egui::pos2(x1, plot.y(b1, total_kb)),
            egui::pos2(x1, plot.y(t1, total_kb)),
            egui::pos2(x0, plot.y(t0, total_kb)),
        ];
        painter.add(egui::Shape::convex_polygon(quad, sys_color, Stroke::NONE));
    }

    // y axis: total at top, zero at bottom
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
    let title = if series.is_empty() {
        "Memory in use"
    } else {
        "Memory by app"
    };
    painter.text(
        plot_rect.right_top(),
        Align2::RIGHT_BOTTOM,
        title,
        FontId::proportional(13.0),
        theme.muted,
    );

    // crosshair snapped to the nearest sample
    if let Some(pointer) = ui.ctx().pointer_latest_pos() {
        if plot_rect.contains(pointer) {
            let mut best = 0;
            let mut best_d = f32::MAX;
            for (i, s) in samples.iter().enumerate() {
                let d = (plot.x(ts_of(s)) - pointer.x).abs();
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            let sample = samples[best];
            let x = plot.x(ts_of(sample));
            painter.line_segment(
                [
                    egui::pos2(x, plot_rect.min.y),
                    egui::pos2(x, plot_rect.max.y),
                ],
                Stroke::new(1.0, theme.muted),
            );
            let lines = tooltip_lines(sample, &series, best, total_kb);
            draw_tooltip(ui, &painter, plot_rect, pointer, &lines, theme);
        }
    }
    let _ = draw_text; // keep the import used for future text cells
}

fn tooltip_lines(
    sample: &Value,
    series: &[(String, Vec<f64>, Color32)],
    idx: usize,
    total_kb: f64,
) -> Vec<String> {
    let mut lines = Vec::new();
    let ts = ts_of(sample) as i64;
    let time = chrono::DateTime::from_timestamp_millis(ts)
        .map(|d| d.format("%H:%M:%S").to_string())
        .unwrap_or_default();
    lines.push(time);
    let total: f64 = if series.is_empty() {
        sample["used_mb"].as_f64().unwrap_or(0.0) * 1024.0
    } else {
        series.iter().map(|(_, v, _)| v[idx]).sum()
    };
    lines.push(format!("Total {}", mib(total as u64)));
    for (name, values, _) in series {
        if values[idx] > 0.0 {
            lines.push(format!("{name} {}", mib(values[idx] as u64)));
        }
    }
    let _ = total_kb;
    lines
}

fn draw_tooltip(
    ui: &Ui,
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
    let _ = ui;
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
    painter.text(
        plot_rect.left_top(),
        Align2::LEFT_BOTTOM,
        "Trim actions",
        FontId::proportional(13.0),
        theme.muted,
    );
}

fn legend(ui: &mut Ui, samples: &[&Value], theme: &Theme, state: &mut RowActionState) {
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
            let key = format!("hidden:{name}");
            let hidden = state.expanded.contains(&key);
            egui::Frame::default()
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    let response = ui
                        .horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                            ui.painter().rect_filled(
                                r,
                                2.0,
                                if hidden { theme.muted } else { *color },
                            );
                            let text = if hidden {
                                RichText::new(name).size(13.0).color(theme.muted)
                            } else {
                                RichText::new(name).size(13.0).color(theme.text)
                            };
                            ui.label(text);
                            ui.label(
                                RichText::new(mib(latest as u64))
                                    .size(13.0)
                                    .monospace()
                                    .color(theme.muted),
                            );
                        })
                        .response;
                    if response.interact(Sense::click()).clicked() {
                        if hidden {
                            state.expanded.remove(&key);
                        } else {
                            state.expanded.insert(key.clone());
                        }
                    }
                });
        }
    });
}
