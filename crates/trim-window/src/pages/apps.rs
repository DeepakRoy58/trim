// Apps: filter input, table with the Apps columns, behavior control, drawer.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use serde_json::Value;

use crate::columns::{apps_columns, Column, ColumnLayout, APPS_ROW_HEIGHT, HEADER_HEIGHT};
use crate::theme::Theme;
use crate::ui::{self as row_actions, RowActionState};

use super::{draw_text, is_system_service};

pub fn apps(
    ui: &mut Ui,
    sample: &Value,
    theme: &Theme,
    state: &mut RowActionState,
    filter: &mut String,
) {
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
            RichText::new(
                "Trim has not seen any apps yet. They appear here as you use your computer.",
            )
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
        draw_text(
            ui,
            col.header,
            cell,
            align,
            FontId::proportional(13.0),
            theme.muted,
        );
    }
}

fn row(
    ui: &mut Ui,
    group: &Value,
    cols: &[Column],
    rects: &[Rect],
    width: f32,
    theme: &Theme,
    state: &mut RowActionState,
) {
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

    // reflow: glide to the new place when the list changes
    let now = std::time::Instant::now();
    let target_y = row_rect.min.y;
    let entry = state
        .row_positions
        .entry(name.to_string())
        .or_insert((target_y, target_y, now));
    if (entry.1 - target_y).abs() > 0.5 {
        let shown = entry.0
            + (entry.1 - entry.0)
                * crate::motion::soft(
                    (now.duration_since(entry.2).as_secs_f32() / 0.3).clamp(0.0, 1.0),
                );
        *entry = (shown, target_y, now);
    }
    let rp = (now.duration_since(entry.2).as_secs_f32() / 0.3).clamp(0.0, 1.0);
    let reflow = if crate::motion::reduced_motion() {
        0.0
    } else {
        entry.0 + (entry.1 - entry.0) * crate::motion::soft(rp) - target_y
    };
    if rp < 1.0 {
        ui.ctx().request_repaint();
    }
    let row_rect = row_rect.translate(Vec2::new(0.0, reflow));

    for (col, rect) in cols.iter().zip(rects.iter()) {
        let cell = Rect::from_min_size(
            egui::pos2(row_rect.min.x + rect.min.x, row_rect.min.y),
            Vec2::new(rect.width(), APPS_ROW_HEIGHT),
        );
        match col.id {
            "swatch" => {
                super::draw_app_marker(ui, cell, name, focused, theme, &mut state.icons);
            }
            "name" => {
                let text_cell = Rect::from_min_size(
                    egui::pos2(cell.min.x + 12.0, cell.min.y),
                    Vec2::new((cell.width() - 12.0).max(0.0), cell.height()),
                );
                draw_text(
                    ui,
                    name,
                    text_cell,
                    Align2::LEFT_CENTER,
                    FontId::proportional(15.0),
                    theme.text,
                );
            }
            "behavior" => behavior_control(ui, cell, group, theme, state),
            "typical" | "peak" => {
                draw_text(
                    ui,
                    "Learning",
                    cell,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme.muted,
                );
            }
            "standby" => {
                draw_text(
                    ui,
                    "0",
                    cell,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme.muted,
                );
            }
            "last_wake" => {
                draw_text(
                    ui,
                    "Never",
                    cell,
                    Align2::LEFT_CENTER,
                    FontId::monospace(13.0),
                    theme.muted,
                );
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

fn behavior_control(
    ui: &mut Ui,
    cell: Rect,
    group: &Value,
    theme: &Theme,
    state: &mut RowActionState,
) {
    let name = group["name"].as_str().unwrap_or("");
    let focused = group["focused"].as_bool().unwrap_or(false);
    let user_kind = trim_core::protected::user_kind(name);
    let label = if focused {
        "In focus"
    } else {
        match user_kind.as_deref() {
            Some("protect") => "Always protect",
            Some("never") => "Never touch",
            Some("standby") => "Allow standby",
            _ => "Automatic",
        }
    };

    let w = 144.0_f32.min(cell.width() - 16.0);
    let rect = Rect::from_min_size(
        egui::pos2(
            cell.min.x + (cell.width() - w) / 2.0,
            cell.center().y - 16.0,
        ),
        Vec2::new(w, 32.0),
    );
    let response = ui
        .allocate_rect(rect, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let open = state.behavior_menu.as_deref() == Some(name);
    let bg = if response.hovered() || open {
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
        egui::pos2(rect.min.x + 12.0, rect.center().y + 1.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        theme.text,
    );
    ui.painter().text(
        egui::pos2(rect.max.x - 12.0, rect.center().y + 1.0),
        Align2::RIGHT_CENTER,
        "▾",
        FontId::proportional(12.0),
        theme.muted,
    );

    if !response.clicked() {
        if open {
            draw_behavior_menu(ui, rect, group, theme, state);
        }
        return;
    }
    state.behavior_menu = if open { None } else { Some(name.to_string()) };
}

fn draw_behavior_menu(
    ui: &mut Ui,
    anchor: Rect,
    group: &Value,
    theme: &Theme,
    state: &mut RowActionState,
) {
    let name = group["name"].as_str().unwrap_or("");
    let mut chosen: Option<Option<&str>> = None;
    let mut custom_limit = false;
    egui::Area::new(ui.make_persistent_id(("behavior-menu", name)))
        .fixed_pos(egui::pos2(anchor.min.x, anchor.max.y + 4.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::default()
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.set_min_width(160.0);
                    for (label, kind) in [
                        ("Automatic", None),
                        ("Always protect", Some("protect")),
                        ("Never touch", Some("never")),
                        ("Allow standby", Some("standby")),
                    ] {
                        let response = ui.add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new(
                                egui::RichText::new(label).size(13.0).color(theme.text),
                            )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(6)),
                        );
                        if response.clicked() {
                            chosen = Some(kind);
                        }
                    }
                    let limit_btn = ui.add_sized(
                        [ui.available_width(), 28.0],
                        egui::Button::new(
                            egui::RichText::new("Custom limit")
                                .size(13.0)
                                .color(theme.text),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(6)),
                    );
                    if limit_btn.clicked() {
                        custom_limit = true;
                    }
                });
        });
    if custom_limit {
        let current_kb = group["pss_kb"].as_u64().unwrap_or(0);
        let (total_kb, _) = crate::ui::memory_now();
        let ceiling = (current_kb * 3 / 2).max(256 * 1024);
        let floor = (current_kb / 4).max(256 * 1024);
        let start = current_kb.clamp(floor, ceiling);
        state.limit_pop = Some(crate::ui::LimitPopover {
            group_id: group["group_id"].as_str().unwrap_or("").to_string(),
            name: name.to_string(),
            anchor,
            current_kb,
            total_kb,
            slider_kb: start,
            selected: 0,
            lowest_kb: state.lowest.get(name).copied().unwrap_or(current_kb),
        });
        state.behavior_menu = None;
        return;
    }
    if let Some(kind) = chosen {
        let sentence = match trim_core::protected::set_user_entry(name, kind) {
            Ok(()) => match kind {
                Some(k) => format!(
                    "{name} is now {} ({k}).",
                    if k == "never" {
                        "never touched"
                    } else {
                        "always protected"
                    }
                ),
                None => format!("{name} is back to automatic."),
            },
            Err(e) => format!("Could not save the choice: {e}"),
        };
        state.say(sentence);
        state.behavior_menu = None;
    }
}

/// Apps page title used by the header bar.
pub fn title() -> &'static str {
    "Apps"
}
