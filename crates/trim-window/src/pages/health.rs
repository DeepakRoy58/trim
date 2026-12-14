// Health: one 64px row per check, with a status tag and the fix hint.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use trim_core::doctor::Check;

use super::draw_text;
use crate::theme::Theme;

pub fn health(ui: &mut Ui, checks: &[Check], theme: &Theme) {
    let passed = checks.iter().filter(|c| c.ok).count();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{passed} of {} checks pass", checks.len()))
                .size(15.0)
                .color(theme.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if small_button(ui, "Copy report", theme).clicked() {
                let report: Vec<String> = checks
                    .iter()
                    .map(|c| format!("{}: {} - {}", c.name, c.status, c.fix))
                    .collect();
                copy(&report.join("\n"));
            }
        });
    });
    ui.add_space(8.0);

    for check in checks {
        row(ui, check, theme);
    }
}

fn row(ui: &mut Ui, check: &Check, theme: &Theme) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 64.0), Sense::hover());
    if ui.rect_contains_pointer(rect) {
        ui.painter().rect_filled(rect, 0.0, theme.hover);
    }

    let tag_width = 120.0;
    let title_rect = Rect::from_min_size(
        egui::pos2(rect.min.x, rect.min.y + 10.0),
        Vec2::new(rect.width() - tag_width - 16.0, 20.0),
    );
    draw_text(
        ui,
        &check.name,
        title_rect,
        Align2::LEFT_TOP,
        FontId::proportional(14.0),
        theme.text,
    );

    let (label, color) = match check.status.as_str() {
        "ok" => ("OK", theme.success),
        "needs" => ("Needs attention", theme.warning),
        _ => ("Unavailable", theme.muted),
    };
    let tag_rect = Rect::from_min_size(
        egui::pos2(rect.max.x - tag_width, rect.min.y + 8.0),
        Vec2::new(tag_width, 24.0),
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
        label,
        FontId::proportional(13.0),
        color,
    );

    let fix_rect = Rect::from_min_size(
        egui::pos2(rect.min.x, rect.min.y + 34.0),
        Vec2::new(rect.width() - 120.0, 20.0),
    );
    draw_text(
        ui,
        &check.fix,
        fix_rect,
        Align2::LEFT_TOP,
        FontId::proportional(13.0),
        theme.muted,
    );

    if !check.ok {
        let btn_rect = Rect::from_min_size(
            egui::pos2(rect.max.x - 96.0, rect.min.y + 34.0),
            Vec2::new(96.0, 24.0),
        );
        let response = ui
            .allocate_rect(btn_rect, Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let bg = if response.hovered() {
            theme.hover
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(btn_rect, 6.0, bg);
        ui.painter().rect_stroke(
            btn_rect,
            6.0,
            Stroke::new(1.0, theme.line),
            egui::StrokeKind::Middle,
        );
        ui.painter().text(
            btn_rect.center() + egui::vec2(0.0, 1.0),
            Align2::CENTER_CENTER,
            "Copy fix",
            FontId::proportional(13.0),
            theme.text,
        );
        if response.clicked() {
            copy(&check.fix);
        }
    }
}

fn small_button(ui: &mut Ui, label: &str, theme: &Theme) -> egui::Response {
    ui.add_sized(
        [110.0, 28.0],
        egui::Button::new(RichText::new(label).size(13.0).color(theme.text))
            .fill(theme.ground)
            .stroke(Stroke::new(1.0, theme.line))
            .corner_radius(egui::CornerRadius::same(6)),
    )
}

fn copy(text: &str) {
    if let Ok(mut child) = std::process::Command::new("wl-copy")
        .stdin(std::process::Stdio::piped())
        .spawn()
    {
        use std::io::Write;
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}
