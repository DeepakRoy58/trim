// Crash reports: what the black box recorded before an unclean shutdown.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use trim_core::blackbox::Sample;

use super::draw_text;
use crate::theme::Theme;

pub fn crash_reports(ui: &mut Ui, theme: &Theme) {
    let samples = trim_core::blackbox::last(600);
    let unclean = trim_core::crash::was_unclean();
    let suspicious: Vec<&Sample> = samples
        .iter()
        .filter(|s| s.oom || s.temp_c > 90.0 || s.pressure_high)
        .collect();

    if !unclean && suspicious.is_empty() {
        ui.label(
            RichText::new(
                "No crashes recorded. If your laptop shuts down unexpectedly, Trim shows what happened here.",
            )
            .size(14.0)
            .color(theme.muted),
        );
        return;
    }

    if unclean {
        ui.label(
            RichText::new("Unclean shutdown detected")
                .size(15.0)
                .strong()
                .color(theme.danger),
        );
        ui.label(
            RichText::new("Trim found a shutdown without a clean marker. The black box recorded the last minute.")
                .size(14.0)
                .color(theme.muted),
        );
        ui.add_space(12.0);
    }

    // list of the recorded problem moments, newest first, one row each
    for sample in suspicious.iter().rev().take(12) {
        row(ui, sample, theme);
    }

    if let Some(last) = suspicious.last() {
        ui.add_space(16.0);
        detail(ui, last, &samples, theme);
    }
}

fn cause(sample: &Sample) -> (&'static str, egui::Color32, &'static str) {
    // placeholder theme colors are replaced by the caller
    if sample.temp_c > 90.0 {
        (
            "Thermal",
            egui::Color32::TRANSPARENT,
            "Shut down at high temperature",
        )
    } else if sample.oom {
        ("Memory", egui::Color32::TRANSPARENT, "Ran out of memory")
    } else {
        (
            "Pressure",
            egui::Color32::TRANSPARENT,
            "Memory pressure was high",
        )
    }
}

fn row(ui: &mut Ui, sample: &Sample, theme: &Theme) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 56.0), Sense::hover());
    if ui.rect_contains_pointer(rect) {
        ui.painter().rect_filled(rect, 0.0, theme.hover);
    }

    let (tag, _, title) = cause(sample);
    let color = if sample.temp_c > 90.0 {
        theme.danger
    } else {
        theme.warning
    };

    let tag_rect = Rect::from_min_size(
        egui::pos2(rect.min.x, rect.min.y + 16.0),
        Vec2::new(96.0, 24.0),
    );
    ui.painter().rect_stroke(
        tag_rect,
        6.0,
        Stroke::new(1.0, color),
        egui::StrokeKind::Middle,
    );
    ui.painter().text(
        tag_rect.center() + egui::vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        tag,
        FontId::proportional(13.0),
        color,
    );

    let when = chrono::DateTime::from_timestamp_millis(sample.ts)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default();
    let title_rect = Rect::from_min_size(
        egui::pos2(rect.min.x + 112.0, rect.min.y + 8.0),
        Vec2::new(rect.width() - 136.0, 20.0),
    );
    draw_text(
        ui,
        &format!("{title} ({:.0} °C)", sample.temp_c),
        title_rect,
        Align2::LEFT_TOP,
        FontId::proportional(14.0),
        theme.text,
    );
    let when_rect = Rect::from_min_size(
        egui::pos2(rect.min.x + 112.0, rect.min.y + 30.0),
        Vec2::new(rect.width() - 136.0, 18.0),
    );
    draw_text(
        ui,
        &when,
        when_rect,
        Align2::LEFT_TOP,
        FontId::proportional(13.0),
        theme.muted,
    );
}

fn detail(ui: &mut Ui, at: &Sample, samples: &[Sample], theme: &Theme) {
    ui.label(
        RichText::new("Last minute before it")
            .size(15.0)
            .strong()
            .color(theme.text),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.label(RichText::new("memory").size(13.0).color(theme.warning));
        ui.label(
            RichText::new(format!("{:.0} MiB", at.used_mb))
                .size(13.0)
                .monospace()
                .color(theme.muted),
        );
        ui.label(RichText::new("temperature").size(13.0).color(theme.danger));
        ui.label(
            RichText::new(format!("{:.0} °C", at.temp_c))
                .size(13.0)
                .monospace()
                .color(theme.muted),
        );
    });
    ui.add_space(4.0);

    // one chart surface: memory (top) and temperature (bottom), shared x
    let width = ui.available_width();
    let height = 180.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, theme.raised);
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme.line),
        egui::StrokeKind::Middle,
    );

    let window: Vec<&Sample> = samples
        .iter()
        .filter(|s| s.ts <= at.ts && at.ts - s.ts <= 60_000)
        .collect();
    if window.len() < 2 {
        return;
    }
    let min_x = window.first().unwrap().ts as f64;
    let max_x = window.last().unwrap().ts as f64;
    let span_x = (max_x - min_x).max(1.0);
    let max_mem = window
        .iter()
        .map(|s| s.used_mb as f64)
        .fold(1.0_f64, f64::max);

    let plot = Rect::from_min_max(
        egui::pos2(rect.min.x + 56.0, rect.min.y + 12.0),
        egui::pos2(rect.max.x - 8.0, rect.max.y - 12.0),
    );
    let x_of = |ts: i64| plot.min.x + ((ts as f64 - min_x) / span_x) as f32 * plot.width();
    let y_mem = |mb: u64| plot.max.y - (mb as f32 / max_mem as f32) * (plot.height() * 0.6);
    let y_temp = |t: f64| plot.max.y - ((t as f32 / 100.0).clamp(0.0, 1.0)) * plot.height();

    // memory line
    let mem_points: Vec<egui::Pos2> = window
        .iter()
        .map(|s| egui::pos2(x_of(s.ts), y_mem(s.used_mb)))
        .collect();
    for pair in mem_points.windows(2) {
        painter.line_segment([pair[0], pair[1]], Stroke::new(1.5, theme.warning));
    }
    // temperature line
    let temp_points: Vec<egui::Pos2> = window
        .iter()
        .map(|s| egui::pos2(x_of(s.ts), y_temp(s.temp_c)))
        .collect();
    for pair in temp_points.windows(2) {
        painter.line_segment([pair[0], pair[1]], Stroke::new(1.5, theme.danger));
    }

    // axis labels
    painter.text(
        egui::pos2(rect.min.x + 8.0, plot.min.y + 2.0),
        Align2::LEFT_TOP,
        format!("{:.0} MiB", max_mem),
        FontId::proportional(13.0),
        theme.muted,
    );
    painter.text(
        egui::pos2(rect.min.x + 8.0, plot.max.y - 2.0),
        Align2::LEFT_BOTTOM,
        "0",
        FontId::proportional(13.0),
        theme.muted,
    );

    ui.add_space(8.0);
    ui.label(
        RichText::new("Top processes at that time")
            .size(13.0)
            .strong()
            .color(theme.text),
    );
    for name in &at.top_names {
        ui.label(
            RichText::new(format!("  {name}"))
                .size(13.0)
                .color(theme.muted),
        );
    }
}
