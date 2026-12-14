// Apps: filter input, table with the Apps columns, behavior control, drawer.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use serde_json::Value;

use crate::columns::{apps_columns, Column, ColumnLayout, APPS_ROW_HEIGHT, HEADER_HEIGHT};
use crate::theme::Theme;
use crate::ui::{self as row_actions, RowActionState};

use super::{draw_text, is_system_service};

pub fn apps(ui: &mut Ui, sample: &Value, theme: &Theme, state: &mut RowActionState, filter: &mut String) {
    let groups = sample["app_groups"].as_array().cloned().unwrap_or_default();

    // filter input: the text lives in the app state so it survives frames
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(RichText::new("Filter").size(13.0).color(theme.muted));
        let edit = egui::TextEdit::singleline(filter)
            .hint_text("Filter apps")
            .desired_width(240.0);
        let _ = ui.add_sized([240.0, 36.0], edit);
        if !filter.is_empty() && ui.button("Clear").clicked() {
            filter.clear();
        }
    });
    ui.add_space(16.0);

    let needle = filter.trim().to_lowercase();
    let groups: Vec<Value> = groups
        .into_iter()
        .filter(|g| {
            needle.is_empty()
                || g["name"]
                    .as_str()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&needle)
        })
        .collect();
    if groups.is_empty() {
        ui.label(
            RichText::new("No apps match that filter.")
                .size(14.0)
                .color(theme.muted),
        );
        return;
    }

    if groups.is_empty() {
        ui.label(
            RichText::new("Trim has not seen any apps yet. They appear here as you use your computer.")
                .size(14.0)
                .color(theme.muted),
        );
        return;
    }

    let (cols, rects) = ColumnLayout::new(apps_columns()).calculate(ui.available_width());
    let width = ui.available_width();

    header(ui, &cols, &rects, width, theme);
    ui.add_space(4.0);

    for group in groups {
        row(ui, &group, &cols, &rects, width, theme, state);
    }
}

fn header(ui: &mut Ui, cols: &[Column], rects: &[Rect], width: f32, theme: &Theme) {
    let (header_rect, _) = ui.allocate_exact_size(Vec2::new(width, HEADER_HEIGHT), Sense::hover());
    for (col, rect) in cols.iter().zip(rects.iter()) {
        let cell = Rect::from_min_size(
            egui::pos2(header_rect.min.x + rect.min.x, header_rect.min.y),
            Vec2::new(rect.width(), HEADER_HEIGHT),
        );
        let align = match col.align {
            crate::columns::ColumnAlign::Left => Align2::LEFT_CENTER,
            crate::columns::ColumnAlign::Right => Align2::RIGHT_CENTER,
            crate::columns::ColumnAlign::Center => Align2::CENTER_CENTER,
        };
        draw_text(ui, col.header, cell, align, FontId::proportional(13.0), theme.muted);
    }
}

fn row(ui: &mut Ui, group: &Value, cols: &[Column], rects: &[Rect], width: f32, theme: &Theme, state: &mut RowActionState) {
    let name = group["name"].as_str().unwrap_or("");
    let focused = group["focused"].as_bool().unwrap_or(false);
    let _protected = group["protected"].as_bool().unwrap_or(false);
    let _frozen = group["frozen"].as_bool().unwrap_or(false);
    let _cap = group["cap_bytes"].as_u64();
    let is_sys = is_system_service(group);
    let group_id = group["group_id"].as_str().unwrap_or("").to_string();

    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, APPS_ROW_HEIGHT), Sense::hover());
    let _response = ui.interact(row_rect, ui.auto_id_with(group_id.clone()), Sense::hover());
    let hovered = ui.rect_contains_pointer(row_rect);
    if hovered {
        ui.painter().rect_filled(row_rect, 0.0, theme.hover);
    }

    for (col, rect) in cols.iter().zip(rects.iter()) {
        let cell = Rect::from_min_size(
            egui::pos2(row_rect.min.x + rect.min.x, row_rect.min.y),
            Vec2::new(rect.width(), APPS_ROW_HEIGHT),
        );
        match col.id {
            "swatch" => {
                let icon_rect = Rect::from_center_size(cell.center(), Vec2::new(16.0, 16.0));
                if let Some(tex) = state.icons.texture(ui.ctx(), name) {
                    ui.painter().image(
                        tex.id(),
                        icon_rect,
                        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                } else {
                    let swatch = Rect::from_min_size(
                        egui::pos2(cell.min.x + 3.0, cell.center().y - 5.0),
                        Vec2::new(10.0, 10.0),
                    );
                    let color = if focused { theme.text } else { theme.app_color(name, 0) };
                    ui.painter().rect_filled(swatch, 2.0, color);
                }
            }
            "name" => {
                let text_cell = Rect::from_min_size(
                    egui::pos2(cell.min.x + 12.0, cell.min.y),
                    Vec2::new((cell.width() - 12.0).max(0.0), cell.height()),
                );
                draw_text(ui, name, text_cell, Align2::LEFT_CENTER, FontId::proportional(15.0), theme.text);
            }
            "behavior" => behavior_control(ui, cell, group, theme),
            "typical" | "peak" => {
                draw_text(ui, "Learning", cell, Align2::RIGHT_CENTER, FontId::monospace(13.0), theme.muted);
            }
            "standby" => {
                draw_text(ui, "0", cell, Align2::RIGHT_CENTER, FontId::monospace(13.0), theme.muted);
            }
            "last_wake" => {
                draw_text(ui, "Never", cell, Align2::LEFT_CENTER, FontId::monospace(13.0), theme.muted);
            }
            _ => {}
        }
    }

    if hovered && !is_sys {
        let actions_rect = Rect::from_min_size(
            egui::pos2(row_rect.min.x + width - 220.0, row_rect.min.y),
            Vec2::new(220.0, APPS_ROW_HEIGHT),
        );
        row_actions::draw_hover_actions(ui, row_rect, actions_rect, group, theme, state);
    }
}

fn behavior_control(ui: &mut Ui, cell: Rect, group: &Value, theme: &Theme) {
    let focused = group["focused"].as_bool().unwrap_or(false);
    let protected = group["protected"].as_bool().unwrap_or(false);
    let label = if protected {
        "Never touch"
    } else if focused {
        "In focus"
    } else {
        "Automatic"
    };

    let w = 144.0_f32.min(cell.width() - 16.0);
    let rect = Rect::from_min_size(
        egui::pos2(cell.min.x + (cell.width() - w) / 2.0, cell.center().y - 16.0),
        Vec2::new(w, 32.0),
    );
    let response = ui.allocate_rect(rect, Sense::click());
    let bg = if response.hovered() { theme.hover } else { theme.raised };
    ui.painter().rect_filled(rect, 6.0, bg);
    ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0, theme.line), egui::StrokeKind::Middle);
    ui.painter().text(
        egui::pos2(rect.min.x + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        theme.text,
    );
    ui.painter().text(
        egui::pos2(rect.max.x - 12.0, rect.center().y),
        Align2::RIGHT_CENTER,
        "▾",
        FontId::proportional(12.0),
        theme.muted,
    );
}

/// Apps page title used by the header bar.
pub fn title() -> &'static str {
    "Apps"
}