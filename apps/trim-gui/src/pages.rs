// the pages of the window. every number here comes from the kernel or the daemon.
use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use serde_json::Value;

use crate::columns::{
    apps_columns, overview_columns, ColumnLayout, APPS_ROW_HEIGHT, HEADER_HEIGHT,
    OVERVIEW_ROW_HEIGHT, SIDEBAR_NARROW, SIDEBAR_WIDE,
};
use crate::theme;

pub fn mib(kb: u64) -> String {
    let m = kb as f64 / 1024.0;
    if m >= 1024.0 {
        format!("{:.2} GiB", (m / 1024.0).floor() * 100.0 / 100.0)
    } else {
        format!("{:.0} MiB", m.round())
    }
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).strong().size(18.0).color(theme::TEXT));
    ui.add_space(2.0);
}

/// a small card with a label and a value.
#[allow(dead_code)]
fn stat(ui: &mut Ui, label: &str, value: String, accent: bool) {
    egui::Frame::default()
        .fill(if accent {
            theme::EMBER_SOFT
        } else {
            theme::PANEL
        })
        .stroke(Stroke::new(1.0, theme::LINE))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width(120.0);
            ui.label(RichText::new(label).size(13.0).color(theme::MUTED));
            ui.label(RichText::new(value).strong().size(18.0).color(if accent {
                theme::EMBER
            } else {
                theme::TEXT
            }));
        });
}

/// properties row - no cards, just label/value pairs with shared baseline
fn properties_row(ui: &mut Ui, sample: &Value) {
    let total = sample["mem"]["total_kb"].as_u64().unwrap_or(1);
    let available = sample["mem"]["available_kb"].as_u64().unwrap_or(total);
    let _used = total.saturating_sub(available);
    let pressure = sample["pressure"]["some_avg10"].as_f64().unwrap_or(0.0);
    let stalls = sample["stall_s"].as_u64().unwrap_or(0);
    let temp = sample["cpu"]["temp_c"].as_f64();
    let cpu = sample["cpu"]["usage_percent"].as_f64().unwrap_or(0.0);
    let swap_total = sample["mem"]["swap_total_kb"].as_u64().unwrap_or(0);
    let swap_free = sample["mem"]["swap_free_kb"].as_u64().unwrap_or(swap_total);
    let swap_used = swap_total.saturating_sub(swap_free);

    let pressure_label = if pressure < 5.0 {
        "Calm"
    } else if pressure < 15.0 {
        "Rising"
    } else {
        "High"
    };
    let pressure_color = if pressure < 5.0 {
        theme::GOOD
    } else if pressure < 15.0 {
        theme::WARN
    } else {
        theme::DANGER
    };
    let temp_color = if temp.unwrap_or(0.0) > 85.0 {
        theme::WARN
    } else if temp.unwrap_or(0.0) > 92.0 {
        theme::DANGER
    } else {
        theme::TEXT
    };

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        prop_item(ui, "Available", mib(available), theme::TEXT);
        prop_item(
            ui,
            "Memory pressure",
            format!("{}, {:.1}%", pressure_label, pressure),
            pressure_color,
        );
        prop_item(
            ui,
            "Swap",
            format!("{} of {}", mib(swap_used), mib(swap_total)),
            theme::TEXT,
        );
        prop_item(ui, "CPU", format!("{:.0}%", cpu), theme::TEXT);
        if let Some(t) = temp {
            prop_item(ui, "Temperature", format!("{:.0} °C", t), temp_color);
        }
        prop_item(ui, "Stalls", format!("{} s", stalls), theme::TEXT);
    });
}

fn prop_item(ui: &mut Ui, label: &str, value: String, value_color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(14.0).color(theme::MUTED));
        ui.add_space(8.0);
        ui.label(RichText::new(value).strong().size(14.0).color(value_color));
    });
}

/// memory bar, app list and the stall meter.
pub fn overview(ui: &mut Ui, sample: &Value) {
    let total = sample["mem"]["total_kb"].as_u64().unwrap_or(1);
    let available = sample["mem"]["available_kb"].as_u64().unwrap_or(total);
    let used = total.saturating_sub(available);
    let sysmem = sample["sysmem_kb"].as_u64().unwrap_or(0);
    let groups = sample["app_groups"].as_array().cloned().unwrap_or_default();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(mib(used))
                .strong()
                .size(40.0)
                .color(theme::TEXT),
        );
        ui.vertical(|ui| {
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("of {} in use", mib(total)))
                    .size(15.0)
                    .color(theme::MUTED),
            );
        });
    });
    ui.add_space(8.0);

    properties_row(ui, sample);
    ui.add_space(20.0);

    memory_bar(ui, total, used, sysmem, &groups);

    ui.add_space(8.0);

    marks_row(ui, total, available);
    ui.add_space(24.0);

    plan_card(ui, &groups);
    ui.add_space(24.0);

    heading(ui, "Apps");
    ui.add_space(6.0);
    app_list(ui, &groups);
}

fn plan_card(ui: &mut Ui, _groups: &[Value]) {
    ui.label(
        RichText::new("If memory gets tight: nothing needed right now.")
            .size(14.0)
            .color(theme::MUTED),
    );
}

fn marks_row(ui: &mut Ui, _total: u64, available: u64) {
    ui.horizontal(|ui| {
        ui.add_space(ui.available_width() - 160.0);
        ui.label(
            RichText::new(format!("{} available", mib(available)))
                .size(14.0)
                .color(theme::MUTED),
        );
    });
}

fn memory_bar(ui: &mut Ui, total: u64, used: u64, sysmem: u64, groups: &[Value]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, theme::GROUND);
    let scale = rect.width() / total.max(1) as f32;
    let mut x = rect.min.x;
    const GAP: f32 = 2.0;
    const MIN_W: f32 = 3.0;

    let focused = groups
        .iter()
        .find(|g| g["focused"].as_bool().unwrap_or(false));
    if let Some(group) = focused {
        let kb = group["pss_kb"].as_u64().unwrap_or(0);
        let width = (kb as f32 * scale).max(MIN_W);
        draw_segment(
            &painter,
            rect,
            x,
            width,
            theme::EMBER,
            group["name"].as_str().unwrap_or(""),
            true,
        );
        x += width + GAP;
    }

    let mut named_groups: Vec<_> = groups
        .iter()
        .filter(|g| !g["focused"].as_bool().unwrap_or(false))
        .filter(|g| {
            let kb = g["pss_kb"].as_u64().unwrap_or(0);
            (kb as f64 / total as f64) >= 0.012
        })
        .collect();

    named_groups.sort_by(|a, b| {
        b["pss_kb"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["pss_kb"].as_u64().unwrap_or(0))
    });

    let named_count = named_groups.len().min(9);
    let other_groups: Vec<_> = named_groups.drain(named_count..).collect();
    let other_kb: u64 = other_groups
        .iter()
        .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
        .sum();

    for group in &named_groups {
        let kb = group["pss_kb"].as_u64().unwrap_or(0);
        let width = (kb as f32 * scale).max(MIN_W);
        let color = theme::color(group["color"].as_str().unwrap_or(""));
        draw_segment(
            &painter,
            rect,
            x,
            width,
            color,
            group["name"].as_str().unwrap_or(""),
            false,
        );
        x += width + GAP;
    }

    if other_kb > 0 {
        let width = (other_kb as f32 * scale).max(MIN_W);
        draw_segment(
            &painter,
            rect,
            x,
            width,
            theme::OTHER,
            &format!(
                "Other apps ({})",
                other_groups.len()
                    + groups
                        .iter()
                        .filter(|g| {
                            let kb = g["pss_kb"].as_u64().unwrap_or(0);
                            (kb as f64 / total as f64) < 0.012
                                && !g["focused"].as_bool().unwrap_or(false)
                                && !is_system_service(g)
                        })
                        .count()
            ),
            false,
        );
        x += width + GAP;
    }

    if sysmem > 0 {
        let width = (sysmem as f32 * scale).max(MIN_W);
        draw_segment(&painter, rect, x, width, theme::SYSTEM, "System", false);
        x += width + GAP;
    }

    let _free_kb = total.saturating_sub(used);
    let free_width = rect.max.x - x;
    if free_width > 0.0 {
        draw_hatched_segment(&painter, rect, x, free_width);
    }

    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, theme::LINE),
        egui::StrokeKind::Middle,
    );
}

fn is_system_service(group: &Value) -> bool {
    let name = group["name"].as_str().unwrap_or("").to_lowercase();
    matches!(
        name.as_str(),
        "pipewire"
            | "pipewire-pulse"
            | "wireplumber"
            | "bash"
            | "zsh"
            | "fish"
            | "kitty"
            | "trim"
            | "trimd"
            | "hyprland"
            | "start-hyprland"
            | "dirmngr"
            | "geoclue"
            | "portal"
            | "systemd-userdbd"
            | "kitten"
    )
}

fn draw_segment(
    painter: &egui::Painter,
    rect: Rect,
    x: f32,
    width: f32,
    color: Color32,
    name: &str,
    _is_focused: bool,
) {
    if width <= 0.0 {
        return;
    }
    let part = Rect::from_min_size(egui::pos2(x, rect.min.y), Vec2::new(width, rect.height()));
    painter.rect_filled(part, 6.0, color);

    if width > 90.0 {
        painter.text(
            part.center(),
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(13.0),
            theme::TEXT,
        );
    }
}

fn draw_hatched_segment(painter: &egui::Painter, rect: Rect, x: f32, width: f32) {
    if width <= 0.0 {
        return;
    }
    let part = Rect::from_min_size(egui::pos2(x, rect.min.y), Vec2::new(width, rect.height()));
    painter.rect_filled(part, 0.0, theme::GROUND);
    let hatch_color = theme::HOVER;
    let stroke = Stroke::new(1.0, hatch_color);
    let spacing = 10.0;
    let start_x = part.min.x;
    let end_x = part.max.x;
    let start_y = part.min.y;
    let end_y = part.max.y;
    let mut x = start_x;
    while x < end_x {
        let p0 = egui::pos2(x, end_y);
        let p1 = egui::pos2(x + (end_y - start_y), start_y);
        if p1.x > end_x {
            break;
        }
        painter.line_segment([p0, p1], stroke);
        x += spacing;
    }
}

/// Calculate column layout for overview page
fn overview_layout(ui: &mut Ui) -> (Vec<crate::columns::Column>, Vec<Rect>, f32) {
    let available_width = ui.available_width();
    let _sidebar_width = if available_width + 32.0 < 1100.0 {
        SIDEBAR_NARROW
    } else {
        SIDEBAR_WIDE
    };
    let layout = ColumnLayout::new(overview_columns(), available_width);
    let (cols, rects) = layout.calculate(available_width, 0.0); // sidebar already accounted for in panel
    let actions_width = layout.actions_width;
    (cols, rects, actions_width)
}

/// Calculate column layout for apps page
fn apps_layout(ui: &mut Ui) -> (Vec<crate::columns::Column>, Vec<Rect>, f32) {
    let available_width = ui.available_width();
    let layout = ColumnLayout::new(apps_columns(), available_width);
    let (cols, rects) = layout.calculate(available_width, 0.0);
    let actions_width = layout.actions_width;
    (cols, rects, actions_width)
}

fn app_list(ui: &mut Ui, groups: &[Value]) {
    // Group apps by state - merge Background and Other apps into single Background group
    let mut focused = Vec::new();
    let mut standby = Vec::new();
    let mut throttled = Vec::new();
    let mut background = Vec::new();

    for group in groups {
        let kb = group["pss_kb"].as_u64().unwrap_or(0);
        let pct = kb as f64
            / groups
                .iter()
                .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
                .sum::<u64>()
                .max(1) as f64;
        let focused_flag = group["focused"].as_bool().unwrap_or(false);
        let frozen = group["frozen"].as_bool().unwrap_or(false);
        let _protected = group["protected"].as_bool().unwrap_or(false);
        let is_sys = is_system_service(group);

        if focused_flag {
            focused.push(group.clone());
        } else if frozen {
            standby.push(group.clone());
        } else if group["cap_bytes"].as_u64().is_some() {
            throttled.push(group.clone());
        } else if pct < 0.012 || is_sys {
            // System services and small apps go into Background
            background.push(group.clone());
        } else {
            background.push(group.clone());
        }
    }

    // Pre-calculate total KB for each group (for memory percentage)
    let total_kb = groups
        .iter()
        .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
        .sum::<u64>()
        .max(1);

    // Get column layout
    let (cols, col_rects, actions_width) = overview_layout(ui);
    let content_width = ui.available_width();

    // Draw header row
    draw_overview_header(ui, &cols, &col_rects, actions_width, content_width);

    // Draw groups
    render_group(
        ui,
        "In focus",
        &focused,
        total_kb,
        &cols,
        &col_rects,
        actions_width,
        content_width,
        true,
    );
    render_group(
        ui,
        "On standby",
        &standby,
        total_kb,
        &cols,
        &col_rects,
        actions_width,
        content_width,
        false,
    );
    render_group(
        ui,
        "Throttled",
        &throttled,
        total_kb,
        &cols,
        &col_rects,
        actions_width,
        content_width,
        false,
    );
    render_group(
        ui,
        "Background",
        &background,
        total_kb,
        &cols,
        &col_rects,
        actions_width,
        content_width,
        false,
    );
}

fn draw_overview_header(
    ui: &mut Ui,
    cols: &[crate::columns::Column],
    col_rects: &[Rect],
    _actions_width: f32,
    content_width: f32,
) {
    let header_height = HEADER_HEIGHT;
    let header_rect = ui
        .allocate_exact_size(Vec2::new(content_width, header_height), Sense::hover())
        .0;

    // Draw column headers
    for (col, rect) in cols.iter().zip(col_rects.iter()) {
        let header_rect = Rect::from_min_size(
            egui::pos2(rect.min.x, header_rect.min.y),
            Vec2::new(rect.width(), header_height),
        );
        ui.painter().text(
            header_rect.center(),
            match col.align {
                crate::columns::ColumnAlign::Left => Align2::LEFT_CENTER,
                crate::columns::ColumnAlign::Right => Align2::RIGHT_CENTER,
                crate::columns::ColumnAlign::Center => Align2::CENTER_CENTER,
            },
            col.header,
            FontId::proportional(13.0),
            theme::MUTED,
        );
    }

    // Actions column has no header
}

#[allow(clippy::too_many_arguments)]
fn render_group(
    ui: &mut Ui,
    title: &str,
    groups: &[Value],
    total_kb: u64,
    cols: &[crate::columns::Column],
    col_rects: &[Rect],
    actions_width: f32,
    content_width: f32,
    is_focused_group: bool,
) {
    if groups.is_empty() {
        return;
    }

    ui.add_space(8.0);
    ui.label(RichText::new(title).size(14.0).strong().color(theme::MUTED));
    ui.add_space(4.0);

    for group in groups {
        draw_overview_row(
            ui,
            group,
            total_kb,
            cols,
            col_rects,
            actions_width,
            content_width,
            is_focused_group,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_overview_row(
    ui: &mut Ui,
    group: &Value,
    _total_kb: u64,
    cols: &[crate::columns::Column],
    col_rects: &[Rect],
    actions_width: f32,
    content_width: f32,
    _is_focused_group: bool,
) {
    let name = group["name"].as_str().unwrap_or("");
    let kb = group["pss_kb"].as_u64().unwrap_or(0);
    let focused = group["focused"].as_bool().unwrap_or(false);
    let frozen = group["frozen"].as_bool().unwrap_or(false);
    let cap = group["cap_bytes"].as_u64();
    let protected = group["protected"].as_bool().unwrap_or(false);
    let cpu = group["cpu_percent"].as_f64().unwrap_or(0.0);
    let is_other = name.starts_with("Other apps");
    let is_sys = is_system_service(group);
    let group_id = group["group_id"].as_str().unwrap_or("").to_string();

    let color = if focused {
        theme::TEXT
    } else {
        theme::color(group["color"].as_str().unwrap_or(""))
    };
    let state = state_text(group);

    // Fixed row height
    let row_rect = ui
        .allocate_exact_size(
            Vec2::new(content_width, OVERVIEW_ROW_HEIGHT),
            Sense::hover(),
        )
        .0;

    // Hover background across full row (including actions area)
    let response = ui.interact(row_rect, ui.auto_id_with(group_id.clone()), Sense::hover());
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(row_rect, 0.0, theme::HOVER);
    }

    // Draw columns
    for (col, rect) in cols.iter().zip(col_rects.iter()) {
        let cell_rect = Rect::from_min_size(
            egui::pos2(rect.min.x, row_rect.min.y),
            Vec2::new(rect.width(), OVERVIEW_ROW_HEIGHT),
        );

        match col.id {
            "swatch" => {
                let swatch_rect = Rect::from_min_size(
                    egui::pos2(cell_rect.min.x, cell_rect.center().y - 5.0),
                    Vec2::new(10.0, 10.0),
                );
                ui.painter().rect_filled(swatch_rect, 2.0, color);
            }
            "name" => {
                let text_x = cell_rect.min.x + 12.0; // after swatch + gap
                draw_text_clipped(
                    ui,
                    name,
                    text_x,
                    cell_rect,
                    OVERVIEW_ROW_HEIGHT,
                    Align2::LEFT_CENTER,
                    FontId::proportional(14.0),
                    if focused { theme::EMBER } else { theme::TEXT },
                );
            }
            "state" => {
                draw_text_clipped(
                    ui,
                    &state,
                    cell_rect.min.x,
                    cell_rect,
                    OVERVIEW_ROW_HEIGHT,
                    Align2::LEFT_CENTER,
                    FontId::proportional(13.0),
                    theme::MUTED,
                );
            }
            "memory" => {
                let mem_text = mib(kb);
                draw_text_clipped(
                    ui,
                    &mem_text,
                    cell_rect.min.x,
                    cell_rect,
                    OVERVIEW_ROW_HEIGHT,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme::TEXT,
                );
            }
            "cpu" => {
                // Only show CPU percentage, not the bracket number (O3)
                let cpu_text = format!("{}%", cpu.round() as u64);
                draw_text_clipped(
                    ui,
                    &cpu_text,
                    cell_rect.min.x,
                    cell_rect,
                    OVERVIEW_ROW_HEIGHT,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme::MUTED,
                );
            }
            _ => {}
        }
    }

    // Draw actions in reserved area (only on hover/focus)
    let actions_rect = Rect::from_min_size(
        egui::pos2(content_width - actions_width, row_rect.min.y),
        Vec2::new(actions_width, OVERVIEW_ROW_HEIGHT),
    );

    if response.hovered() && !is_other && !is_sys {
        draw_hover_actions(
            ui,
            row_rect,
            actions_rect,
            group_id,
            focused,
            frozen,
            cap.is_some(),
            protected,
        );
    }

    if is_other {
        // Expand indicator for Other apps
        let indicator_rect = Rect::from_min_size(
            egui::pos2(actions_rect.min.x - 30.0, row_rect.center().y - 10.0),
            Vec2::new(20.0, 20.0),
        );
        ui.painter().text(
            indicator_rect.center(),
            Align2::CENTER_CENTER,
            "▶",
            FontId::proportional(13.0),
            theme::MUTED,
        );
    }
}

/// Draw text clipped to cell rect with ellipsis
#[allow(clippy::too_many_arguments)]
fn draw_text_clipped(
    ui: &mut Ui,
    text: &str,
    cell_x: f32,
    cell_rect: Rect,
    row_height: f32,
    align: Align2,
    font: FontId,
    color: Color32,
) {
    let text_rect = Rect::from_min_size(
        egui::pos2(cell_x, cell_rect.min.y),
        Vec2::new(cell_rect.width(), row_height),
    );

    // Draw directly with painter, using clip_rect
    let painter = ui.painter_at(text_rect);
    let galley = painter.layout_no_wrap(text.to_string(), font, color);
    let pos = match align {
        Align2::LEFT_CENTER => text_rect.left_center(),
        Align2::RIGHT_CENTER => text_rect.right_center(),
        Align2::CENTER_CENTER => text_rect.center(),
        _ => text_rect.left_center(),
    };
    painter.galley(pos, galley, color);
}

#[allow(clippy::too_many_arguments)]
fn draw_hover_actions(
    ui: &mut Ui,
    row_rect: Rect,
    actions_rect: Rect,
    group_id: String,
    focused: bool,
    frozen: bool,
    has_cap: bool,
    protected: bool,
) {
    let btn_height = 28.0;
    let btn_padding = 12.0;
    type ActionItem<'a> = (&'a str, bool, Box<dyn FnOnce()>);

    let gap = 8.0;
    let y = row_rect.center().y - btn_height / 2.0;
    let mut x = actions_rect.min.x + 8.0; // small padding from left edge of actions area

    let gid = group_id.clone();

    let mut actions: Vec<ActionItem<'_>> = Vec::new();

    if focused {
        actions.push(("More", false, Box::new(|| {})));
    } else if protected {
        actions.push(("Allow Trim to touch", false, Box::new(|| {})));
    } else if frozen {
        let gid_wake = gid.clone();
        let gid_close = gid.clone();
        actions.push((
            "Wake",
            true,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["wake", &gid_wake])
                    .status();
            }),
        ));
        actions.push((
            "Close",
            false,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["close", &gid_close])
                    .status();
            }),
        ));
        actions.push(("More", false, Box::new(|| {})));
    } else if has_cap {
        let gid_unwrap = gid.clone();
        let gid_freeze = gid.clone();
        let gid_close = gid.clone();
        actions.push((
            "Remove cap",
            true,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["unwrap", &gid_unwrap])
                    .status();
            }),
        ));
        actions.push((
            "Freeze",
            false,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["freeze", &gid_freeze])
                    .status();
            }),
        ));
        actions.push((
            "Close",
            false,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["close", &gid_close])
                    .status();
            }),
        ));
        actions.push(("More", false, Box::new(|| {})));
    } else {
        let gid_limit = gid.clone();
        let gid_freeze = gid.clone();
        let gid_close = gid.clone();
        actions.push((
            "Limit",
            true,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["limit", &gid_limit, "2GiB"])
                    .status();
            }),
        ));
        actions.push((
            "Freeze",
            false,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["freeze", &gid_freeze])
                    .status();
            }),
        ));
        actions.push((
            "Close",
            false,
            Box::new(move || {
                let _ = std::process::Command::new("trim")
                    .args(["close", &gid_close])
                    .status();
            }),
        ));
        actions.push(("More", false, Box::new(|| {})));
    }

    for (label, _primary, on_click) in actions {
        let btn_width = ui
            .painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(13.0), theme::TEXT)
            .size()
            .x
            + 2.0 * btn_padding;

        // Check if button fits in actions area
        if x + btn_width > actions_rect.max.x - 8.0 {
            break; // No more space
        }

        let btn_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(btn_width, btn_height));

        // Use ui.allocate_rect with Sense::click for proper button interaction
        let response = ui.allocate_rect(btn_rect, Sense::click());
        let hovered = response.hovered();
        let clicked = response.clicked();

        // Neutral button style: 1px border, no fill, hover background only
        let border_color = theme::LINE;
        let bg_color = if hovered {
            theme::HOVER
        } else {
            theme::TRANSPARENT
        };
        let text_color = theme::TEXT;

        ui.painter().rect_filled(btn_rect, 4.0, bg_color);
        ui.painter().rect_stroke(
            btn_rect,
            4.0,
            Stroke::new(1.0, border_color),
            egui::StrokeKind::Middle,
        );
        ui.painter().text(
            btn_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(13.0),
            text_color,
        );

        if clicked {
            on_click();
            ui.ctx().request_repaint();
        }

        x += btn_width + gap;
    }
}

fn state_text(group: &Value) -> String {
    let mut state = Vec::new();
    if group["focused"].as_bool().unwrap_or(false) {
        state.push("In focus, protected".to_string());
    }
    if group["frozen"].as_bool().unwrap_or(false) {
        state.push("On standby".to_string());
    }
    if let Some(cap) = group["cap_bytes"].as_u64() {
        state.push(format!("Capped at {}", trim_core::fmt::human_size(cap)));
    }
    if group["protected"].as_bool().unwrap_or(false) && !group["focused"].as_bool().unwrap_or(false)
    {
        state.push("Protected".to_string());
    }
    if state.is_empty() {
        "Background".to_string()
    } else {
        state.join(", ")
    }
}

/// what Trim did, and the buttons to undo it.
#[allow(dead_code)]
pub fn actions(ui: &mut Ui, journal: &[trim_core::journal::Entry], message: &mut Option<String>) {
    heading(ui, "Actions");
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Undo the last action").clicked() {
            match trim_control::undo_last() {
                Ok(Some(sentence)) => *message = Some(sentence),
                Ok(None) => *message = Some("There was nothing to undo.".to_string()),
                Err(e) => *message = Some(format!("Cannot undo: {e}")),
            }
        }
        if ui.button("Release every limit and freeze").clicked() {
            match trim_control::release_all() {
                Ok(()) => *message = Some("Released every limit and freeze.".to_string()),
                Err(e) => *message = Some(format!("Cannot release: {e}")),
            }
        }
    });
    if let Some(message) = message.as_ref() {
        ui.add_space(8.0);
        ui.label(
            RichText::new(message.clone())
                .size(14.0)
                .color(theme::EMBER),
        );
    }
    ui.add_space(18.0);
    if journal.is_empty() {
        ui.label(
            RichText::new("Trim has not changed anything yet.")
                .size(14.0)
                .color(theme::MUTED),
        );
        return;
    }
    egui::Grid::new("journal")
        .num_columns(2)
        .spacing([24.0, 10.0])
        .show(ui, |ui| {
            for entry in journal {
                ui.add_sized(
                    Vec2::new(80.0, 24.0),
                    egui::Label::new(
                        RichText::new(entry.kind.clone())
                            .size(13.0)
                            .color(theme::MUTED),
                    ),
                );
                ui.label(RichText::new(entry.sentence.clone()).size(14.0));
                ui.end_row();
            }
        });
}

/// the rules file and what it says.
#[allow(dead_code)]
pub fn rules(ui: &mut Ui, rules: &Result<Vec<trim_policy::rules::Rule>, String>) {
    heading(ui, "Rules");
    ui.add_space(4.0);
    match rules {
        Err(e) => {
            ui.label(
                RichText::new(format!("The rules file has an error: {e}"))
                    .size(14.0)
                    .color(theme::DANGER),
            );
        }
        Ok(list) if list.is_empty() => {
            ui.label(
                RichText::new("No rules yet.")
                    .size(14.0)
                    .color(theme::MUTED),
            );
        }
        Ok(list) => {
            for rule in list {
                egui::Frame::default()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(1.0, theme::LINE))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("When {} is focused", rule.focus))
                                .strong()
                                .size(15.0),
                        );
                        ui.add_space(6.0);
                        for action in &rule.actions {
                            let line = match action {
                                trim_policy::rules::Action::Limit { app, bytes } => {
                                    format!("Cap {app} at {}", trim_core::fmt::human_size(*bytes))
                                }
                                trim_policy::rules::Action::Freeze { app, after } => match after {
                                    Some(d) => format!(
                                        "Put {app} on standby after {} minutes away",
                                        d.seconds / 60
                                    ),
                                    None => format!("Put {app} on standby"),
                                },
                            };
                            ui.label(RichText::new(line).size(14.0).color(theme::MUTED));
                        }
                    });
                ui.add_space(10.0);
            }
        }
    }
    ui.add_space(12.0);
    if let Some(path) = trim_policy::rules::config_path() {
        ui.label(
            RichText::new(format!("Rules live in {}", path.display()))
                .size(13.0)
                .color(theme::MUTED),
        );
    }
}

/// memory history from the black box file.
#[allow(dead_code)]
pub fn history(ui: &mut Ui, samples: &[Value]) {
    heading(ui, "History");
    ui.add_space(4.0);
    if samples.len() < 2 {
        ui.label(
            RichText::new("The black box is still filling up.")
                .size(14.0)
                .color(theme::MUTED),
        );
        return;
    }
    let used: Vec<(f64, f64)> = samples
        .iter()
        .map(|s| {
            (
                s["ts"].as_f64().unwrap_or(0.0) / 1000.0,
                s["used_mb"].as_f64().unwrap_or(0.0),
            )
        })
        .collect();
    let min_x = used.first().map(|p| p.0).unwrap_or(0.0);
    let max_x = used.last().map(|p| p.0).unwrap_or(1.0);
    let max_y = used.iter().map(|p| p.1).fold(0.0_f64, f64::max);
    let min_y = used.iter().map(|p| p.1).fold(f64::MAX, f64::min);

    let height = 240.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, theme::PANEL);

    let span_x = (max_x - min_x).max(1.0);
    let span_y = (max_y - min_y).max(1.0);
    let points: Vec<egui::Pos2> = used
        .iter()
        .map(|(x, y)| {
            let px = rect.min.x + ((x - min_x) / span_x) as f32 * (rect.width() - 24.0) + 12.0;
            let py = rect.max.y - 12.0 - ((y - min_y) / span_y) as f32 * (rect.height() - 44.0);
            egui::pos2(px, py)
        })
        .collect();
    if points.len() > 1 {
        let stroke = Stroke::new(2.0, theme::EMBER);
        for pair in points.windows(2) {
            painter.line_segment([pair[0], pair[1]], stroke);
        }
        painter.circle_filled(points[points.len() - 1], 4.0, theme::EMBER);
    }
    painter.text(
        egui::pos2(rect.min.x + 12.0, rect.min.y + 8.0),
        Align2::LEFT_TOP,
        format!("used memory, {:.0} MiB to {:.0} MiB", min_y, max_y),
        FontId::proportional(13.0),
        theme::MUTED,
    );
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme::LINE),
        egui::StrokeKind::Middle,
    );
    ui.add_space(8.0);
    let first_ts = samples.first().and_then(|s| s["ts"].as_i64()).unwrap_or(0);
    let last_ts = samples.last().and_then(|s| s["ts"].as_i64()).unwrap_or(0);
    let span = (last_ts - first_ts).max(0);
    ui.horizontal_wrapped(|ui| {
        prop_item(ui, "Samples", samples.len().to_string(), theme::TEXT);
        prop_item(ui, "Span", format!("{} minutes", span / 60), theme::TEXT);
        prop_item(ui, "Peak", format!("{:.0} MiB", max_y), theme::TEXT);
    });
}

/// health checks with the fix for each one.
pub fn health(ui: &mut Ui, checks: &[trim_core::doctor::Check]) {
    heading(ui, "Health");
    ui.add_space(4.0);
    egui::Grid::new("health")
        .num_columns(3)
        .spacing([24.0, 12.0])
        .show(ui, |ui| {
            for check in checks {
                ui.horizontal(|ui| {
                    let color = if check.ok { theme::GOOD } else { theme::WARN };
                    ui.add_sized(
                        Vec2::new(10.0, 22.0),
                        egui::Label::new(RichText::new("").background_color(color)),
                    );
                    ui.label(
                        RichText::new(check.name.clone())
                            .strong()
                            .size(14.0)
                            .color(theme::TEXT),
                    );
                });
                ui.label(
                    RichText::new(check.status.clone())
                        .size(13.0)
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new(check.fix.clone())
                        .size(13.0)
                        .color(theme::MUTED),
                );
                ui.end_row();
            }
        });
}

/// timeline: stall seconds per minute + stacked per-app memory
pub fn timeline(ui: &mut Ui, history: &[Value], journal: &[trim_core::journal::Entry]) {
    heading(ui, "Timeline");
    ui.add_space(4.0);

    if history.len() < 2 {
        ui.label(
            RichText::new("The black box is still filling up.")
                .size(14.0)
                .color(theme::MUTED),
        );
        return;
    }

    draw_stalls_chart(ui, history);
    ui.add_space(20.0);

    draw_stacked_memory(ui, history);
    ui.add_space(20.0);

    draw_action_markers(ui, journal);
    ui.add_space(16.0);

    draw_timeline_legend(ui, history);
}

fn draw_stalls_chart(ui: &mut Ui, history: &[Value]) {
    let stalls: Vec<(f64, f64)> = history
        .iter()
        .map(|s| {
            (
                s["ts"].as_f64().unwrap_or(0.0) / 1000.0,
                s["stall_s"].as_f64().unwrap_or(0.0),
            )
        })
        .collect();

    let min_x = stalls.first().map(|p| p.0).unwrap_or(0.0);
    let max_x = stalls.last().map(|p| p.0).unwrap_or(1.0);
    let max_y = stalls.iter().map(|p| p.1).fold(0.0_f64, f64::max);

    let height = 120.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, theme::PANEL);
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme::LINE),
        egui::StrokeKind::Middle,
    );

    let span_x = (max_x - min_x).max(1.0);
    let span_y = max_y.max(1.0);
    let points: Vec<egui::Pos2> = stalls
        .iter()
        .map(|(x, y)| {
            let px = rect.min.x + ((x - min_x) / span_x) as f32 * (rect.width() - 24.0) + 12.0;
            let py = rect.max.y - 12.0 - ((y / span_y) as f32) * (rect.height() - 24.0);
            egui::pos2(px, py)
        })
        .collect();

    if points.len() > 1 {
        let stroke = Stroke::new(1.5, theme::WARN);
        for pair in points.windows(2) {
            painter.line_segment([pair[0], pair[1]], stroke);
        }
    }

    painter.text(
        egui::pos2(rect.min.x + 12.0, rect.min.y + 8.0),
        Align2::LEFT_TOP,
        "Memory stalls per minute (seconds)",
        FontId::proportional(13.0),
        theme::MUTED,
    );

    let zero_y = rect.max.y - 12.0;
    painter.line_segment(
        [
            egui::pos2(rect.min.x + 12.0, zero_y),
            egui::pos2(rect.max.x - 12.0, zero_y),
        ],
        Stroke::new(1.0, theme::LINE),
    );
}

fn draw_stacked_memory(ui: &mut Ui, history: &[Value]) {
    if history.is_empty() {
        return;
    }

    let latest = history.last().unwrap();
    let mut app_sizes: Vec<(String, u64)> = Vec::new();
    if let Some(groups) = latest["app_groups"].as_array() {
        for g in groups {
            if let Some(name) = g["name"].as_str() {
                app_sizes.push((name.to_string(), g["pss_kb"].as_u64().unwrap_or(0)));
            }
        }
    }
    app_sizes.sort_by_key(|a| std::cmp::Reverse(a.1));
    let top_apps: Vec<String> = app_sizes.into_iter().take(8).map(|(n, _)| n).collect();

    let height = 280.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, theme::PANEL);
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme::LINE),
        egui::StrokeKind::Middle,
    );

    let min_x = history
        .first()
        .and_then(|s| s["ts"].as_f64())
        .unwrap_or(0.0)
        / 1000.0;
    let max_x = history.last().and_then(|s| s["ts"].as_f64()).unwrap_or(1.0) / 1000.0;
    let span_x = (max_x - min_x).max(1.0);

    for app_name in &top_apps {
        let color = theme::color(&format!("{:x}", app_name.len()));
        let mut points = Vec::new();

        for s in history {
            let ts = s["ts"].as_f64().unwrap_or(0.0) / 1000.0;
            let kb = s["app_groups"]
                .as_array()
                .and_then(|groups| {
                    groups
                        .iter()
                        .find(|g| g["name"].as_str() == Some(app_name))
                        .and_then(|g| g["pss_kb"].as_u64())
                })
                .unwrap_or(0);

            let px = rect.min.x + ((ts - min_x) / span_x) as f32 * (rect.width() - 24.0) + 12.0;
            let py =
                rect.max.y - 12.0 - (kb as f32 / 1024.0 / 1024.0) * (rect.height() - 24.0) * 0.1;
            points.push(egui::pos2(px, py));
        }

        if points.len() > 1 {
            let stroke = Stroke::new(1.5, color);
            for pair in points.windows(2) {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
        }
    }

    painter.text(
        egui::pos2(rect.min.x + 12.0, rect.min.y + 8.0),
        Align2::LEFT_TOP,
        "Stacked per-app memory (GiB)",
        FontId::proportional(13.0),
        theme::MUTED,
    );
}

fn draw_action_markers(ui: &mut Ui, journal: &[trim_core::journal::Entry]) {
    if journal.is_empty() {
        return;
    }

    ui.label(
        RichText::new("Trim actions on timeline")
            .strong()
            .size(14.0)
            .color(theme::TEXT),
    );
    ui.add_space(8.0);

    for entry in journal.iter().rev().take(10) {
        let time_str = chrono::DateTime::from_timestamp(entry.ts, 0)
            .map(|dt| dt.format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let kind_color = match entry.kind.as_str() {
            "limit" | "rule-limit" => theme::EMBER,
            "freeze" | "rule-freeze" => theme::WARN,
            "release" => theme::GOOD,
            _ => theme::MUTED,
        };

        ui.horizontal(|ui| {
            ui.add_sized(
                [10.0, 22.0],
                egui::Label::new(RichText::new("●").size(14.0).color(kind_color)),
            );
            ui.label(
                RichText::new(time_str)
                    .size(13.0)
                    .monospace()
                    .color(theme::MUTED),
            );
            ui.label(
                RichText::new(entry.kind.clone())
                    .size(13.0)
                    .color(kind_color),
            );
            ui.label(
                RichText::new(entry.sentence.clone())
                    .size(13.0)
                    .color(theme::TEXT),
            );
        });
    }
}

fn draw_timeline_legend(ui: &mut Ui, history: &[Value]) {
    ui.add_space(8.0);
    ui.label(
        RichText::new("Apps in timeline")
            .size(13.0)
            .strong()
            .color(theme::MUTED),
    );
    ui.add_space(4.0);

    let latest = history.last().unwrap();
    if let Some(groups) = latest["app_groups"].as_array() {
        ui.horizontal_wrapped(|ui| {
            for g in groups.iter().take(12) {
                let color = theme::color(g["color"].as_str().unwrap_or(""));
                let name = g["name"].as_str().unwrap_or("");
                let kb = g["pss_kb"].as_u64().unwrap_or(0);

                egui::Frame::default()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(1.0, theme::LINE))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [10.0, 22.0],
                                egui::Label::new(RichText::new("").background_color(color)),
                            );
                            ui.label(RichText::new(name).size(13.0).color(theme::TEXT));
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(mib(kb))
                                    .size(13.0)
                                    .monospace()
                                    .color(theme::MUTED),
                            );
                        });
                    });
            }
        });
    }
}

/// crash reports: list and detail as in brief section 6.7
pub fn crash_reports(ui: &mut Ui) {
    heading(ui, "Crash reports");
    ui.add_space(4.0);

    let reports = trim_core::blackbox::last(5);

    if reports.is_empty() {
        ui.label(
            RichText::new("No crashes recorded. If your laptop shuts down unexpectedly, Trim shows what happened here.")
                .size(14.0)
                .color(theme::MUTED),
        );
        return;
    }

    let unclean = reports.iter().any(|r| r.oom || r.temp_c > 90.0);

    if unclean {
        egui::Frame::default().fill(Color32::from_rgb(0xfd, 0xef, 0xe5)).stroke(Stroke::new(1.0, theme::WARN)).corner_radius(8.0).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized([24.0, 24.0], egui::Label::new(RichText::new("⚠").size(20.0)));
                ui.vertical(|ui| {
                    ui.label(RichText::new("Unclean shutdown detected").strong().size(15.0).color(theme::DANGER));
                    ui.label(RichText::new("Trim found a shutdown without a clean marker. The black box recorded the last minute.").size(14.0).color(theme::TEXT));
                });
            });
        });
        ui.add_space(16.0);
    }

    for report in &reports {
        if report.oom || report.temp_c > 90.0 {
            egui::Frame::default()
                .fill(theme::PANEL)
                .stroke(Stroke::new(1.0, theme::LINE))
                .corner_radius(8.0)
                .inner_margin(egui::Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let kind = if report.temp_c > 90.0 {
                            "Thermal"
                        } else if report.oom {
                            "Memory (OOM)"
                        } else {
                            "Unknown"
                        };
                        let kind_color = if report.temp_c > 90.0 {
                            theme::DANGER
                        } else {
                            theme::WARN
                        };
                        ui.add_sized(
                            [10.0, 24.0],
                            egui::Label::new(RichText::new("●").size(16.0).color(kind_color)),
                        );
                        ui.vertical(|ui| {
                            ui.label(RichText::new(kind).strong().size(15.0).color(kind_color));
                            ui.label(
                                RichText::new(format!("Temperature: {:.0} °C", report.temp_c))
                                    .size(13.0)
                                    .color(theme::MUTED),
                            );
                        });
                    });
                    ui.add_space(12.0);

                    let recent = trim_core::blackbox::last(60);
                    if recent.len() >= 2 {
                        let height = 160.0;
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), height),
                            Sense::hover(),
                        );
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 8.0, theme::PANEL);

                        let min_x = recent.first().map(|p| p.ts).unwrap_or(0) as f64;
                        let max_x = recent.last().map(|p| p.ts).unwrap_or(1) as f64;
                        let max_y = recent
                            .iter()
                            .map(|p| p.used_mb as f64)
                            .fold(0.0_f64, f64::max);
                        let min_y = recent
                            .iter()
                            .map(|p| p.used_mb as f64)
                            .fold(f64::MAX, f64::min);
                        let span_x = (max_x - min_x).max(1.0);
                        let span_y = (max_y - min_y).max(1.0);

                        let points: Vec<egui::Pos2> = recent
                            .iter()
                            .map(|p| {
                                let px = rect.min.x
                                    + ((p.ts as f64 - min_x) / span_x) as f32
                                        * (rect.width() - 24.0)
                                    + 12.0;
                                let py = rect.max.y
                                    - 12.0
                                    - ((p.used_mb as f64 - min_y) / span_y) as f32
                                        * (rect.height() - 44.0);
                                egui::pos2(px, py)
                            })
                            .collect();

                        if points.len() > 1 {
                            let stroke = Stroke::new(2.0, theme::DANGER);
                            for pair in points.windows(2) {
                                painter.line_segment([pair[0], pair[1]], stroke);
                            }
                            painter.circle_filled(points[points.len() - 1], 4.0, theme::DANGER);
                        }

                        painter.text(
                            egui::pos2(rect.min.x + 12.0, rect.min.y + 8.0),
                            Align2::LEFT_TOP,
                            format!("Last 60 seconds: {:.0} MiB to {:.0} MiB", min_y, max_y),
                            FontId::proportional(13.0),
                            theme::MUTED,
                        );

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Top processes at shutdown:")
                                .size(13.0)
                                .strong()
                                .color(theme::TEXT),
                        );
                        for name in &report.top_names {
                            ui.label(
                                RichText::new(format!("  • {}", name))
                                    .size(13.0)
                                    .color(theme::MUTED),
                            );
                        }
                    }
                });
            ui.add_space(16.0);
        }
    }
}

/// apps page: table with behavior selector, typical memory, peak, standby count, last wake
pub fn apps_page(ui: &mut Ui, sample: &Value) {
    // No duplicate "Apps" heading - the header bar shows the page title
    ui.add_space(4.0);

    let groups = sample["app_groups"].as_array().cloned().unwrap_or_default();

    if groups.is_empty() {
        ui.label(
            RichText::new(
                "Trim has not seen any apps yet. They appear here as you use your computer.",
            )
            .size(14.0)
            .color(theme::MUTED),
        );
        return;
    }

    // Filter input: 36px, 1px border, raised background, placeholder
    ui.horizontal(|ui| {
        ui.label(RichText::new("Filter").size(13.0).color(theme::MUTED));
        ui.add_space(8.0);
        let mut filter_text = String::new();
        let filter_response = ui.add_sized(
            [200.0, 36.0],
            egui::TextEdit::singleline(&mut filter_text)
                .hint_text("Filter apps")
                .desired_width(200.0),
        );
        if filter_response.changed() {
            // TODO: implement filtering
        }
    });
    ui.add_space(16.0);

    // Get column layout
    let (cols, col_rects, actions_width) = apps_layout(ui);
    let content_width = ui.available_width();

    // Draw header row
    draw_apps_header(ui, &cols, &col_rects, actions_width, content_width);

    ui.add_space(4.0);

    for group in groups {
        draw_apps_row(ui, &group, &cols, &col_rects, actions_width, content_width);
    }
}

fn draw_apps_header(
    ui: &mut Ui,
    cols: &[crate::columns::Column],
    col_rects: &[Rect],
    _actions_width: f32,
    content_width: f32,
) {
    let header_height = HEADER_HEIGHT;
    let header_rect = ui
        .allocate_exact_size(Vec2::new(content_width, header_height), Sense::hover())
        .0;

    // Draw column headers aligned with their columns
    for (col, rect) in cols.iter().zip(col_rects.iter()) {
        let header_rect = Rect::from_min_size(
            egui::pos2(rect.min.x, header_rect.min.y),
            Vec2::new(rect.width(), header_height),
        );
        ui.painter().text(
            header_rect.center(),
            match col.align {
                crate::columns::ColumnAlign::Left => Align2::LEFT_CENTER,
                crate::columns::ColumnAlign::Right => Align2::RIGHT_CENTER,
                crate::columns::ColumnAlign::Center => Align2::CENTER_CENTER,
            },
            col.header,
            FontId::proportional(13.0),
            theme::MUTED,
        );
    }

    // Actions column has no header
}

fn draw_apps_row(
    ui: &mut Ui,
    group: &Value,
    cols: &[crate::columns::Column],
    col_rects: &[Rect],
    actions_width: f32,
    content_width: f32,
) {
    let name = group["name"].as_str().unwrap_or("");
    let _kb = group["pss_kb"].as_u64().unwrap_or(0);
    let focused = group["focused"].as_bool().unwrap_or(false);
    let protected = group["protected"].as_bool().unwrap_or(false);
    let frozen = group["frozen"].as_bool().unwrap_or(false);
    let cap = group["cap_bytes"].as_u64();
    let group_id = group["group_id"].as_str().unwrap_or("").to_string();
    let is_sys = is_system_service(group);

    let color = if focused {
        theme::TEXT
    } else {
        theme::color(group["color"].as_str().unwrap_or(""))
    };

    // Fixed row height
    let row_rect = ui
        .allocate_exact_size(Vec2::new(content_width, APPS_ROW_HEIGHT), Sense::hover())
        .0;

    // Hover background across full row
    let response = ui.interact(row_rect, ui.auto_id_with(group_id.clone()), Sense::hover());
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(row_rect, 0.0, theme::HOVER);
    }

    // Draw columns
    for (col, rect) in cols.iter().zip(col_rects.iter()) {
        let cell_rect = Rect::from_min_size(
            egui::pos2(rect.min.x, row_rect.min.y),
            Vec2::new(rect.width(), APPS_ROW_HEIGHT),
        );

        match col.id {
            "swatch" => {
                let swatch_rect = Rect::from_min_size(
                    egui::pos2(cell_rect.min.x, cell_rect.center().y - 5.0),
                    Vec2::new(10.0, 10.0),
                );
                ui.painter().rect_filled(swatch_rect, 2.0, color);
            }
            "name" => {
                let text_x = cell_rect.min.x + 12.0;
                draw_text_clipped(
                    ui,
                    name,
                    text_x,
                    cell_rect,
                    APPS_ROW_HEIGHT,
                    Align2::LEFT_CENTER,
                    FontId::proportional(14.0),
                    if focused { theme::EMBER } else { theme::TEXT },
                );
            }
            "behavior" => {
                // Behavior dropdown in Behavior column, vertically centered, 144x32
                let dropdown_width = f32::min(144.0, cell_rect.width() - 16.0);
                let dropdown_rect = Rect::from_min_size(
                    egui::pos2(
                        cell_rect.min.x + (cell_rect.width() - dropdown_width) / 2.0,
                        cell_rect.center().y - 16.0,
                    ),
                    Vec2::new(dropdown_width, 32.0),
                );

                let behavior = if protected {
                    "Never touch"
                } else if focused {
                    "In focus"
                } else {
                    "Automatic"
                };
                let behavior_sel = behavior.to_string();

                // Use a button that opens a menu for behavior selection
                let btn_response = ui.allocate_rect(dropdown_rect, Sense::click());
                let hovered = btn_response.hovered();

                // Draw dropdown appearance
                ui.painter().rect_filled(
                    dropdown_rect,
                    4.0,
                    if hovered { theme::HOVER } else { theme::PANEL },
                );
                ui.painter().rect_stroke(
                    dropdown_rect,
                    4.0,
                    Stroke::new(1.0, theme::LINE),
                    egui::StrokeKind::Middle,
                );

                // Text
                ui.painter().text(
                    dropdown_rect.center(),
                    Align2::CENTER_CENTER,
                    &behavior_sel,
                    FontId::proportional(13.0),
                    theme::TEXT,
                );

                // Chevron
                ui.painter().text(
                    egui::pos2(dropdown_rect.max.x - 20.0, dropdown_rect.center().y),
                    Align2::CENTER_CENTER,
                    "▼",
                    FontId::proportional(11.0),
                    theme::MUTED,
                );

                // TODO: Implement dropdown menu on click
                if btn_response.clicked() {
                    // Cycle through behaviors for now
                }
            }
            "typical" => {
                // Show "Learning" if not enough samples (A3)
                let typical_text = "Learning";
                draw_text_clipped(
                    ui,
                    typical_text,
                    cell_rect.min.x,
                    cell_rect,
                    APPS_ROW_HEIGHT,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme::MUTED,
                );
            }
            "peak" => {
                let peak_text = "Learning";
                draw_text_clipped(
                    ui,
                    peak_text,
                    cell_rect.min.x,
                    cell_rect,
                    APPS_ROW_HEIGHT,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme::MUTED,
                );
            }
            "standby" => {
                draw_text_clipped(
                    ui,
                    "0",
                    cell_rect.min.x,
                    cell_rect,
                    APPS_ROW_HEIGHT,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme::MUTED,
                );
            }
            "last_wake" => {
                draw_text_clipped(
                    ui,
                    "Never",
                    cell_rect.min.x,
                    cell_rect,
                    APPS_ROW_HEIGHT,
                    Align2::LEFT_CENTER,
                    FontId::monospace(13.0),
                    theme::MUTED,
                );
            }
            _ => {}
        }
    }

    // Draw actions in reserved area (only on hover/focus)
    let actions_rect = Rect::from_min_size(
        egui::pos2(content_width - actions_width, row_rect.min.y),
        Vec2::new(actions_width, APPS_ROW_HEIGHT),
    );

    if response.hovered() && !is_sys {
        draw_hover_actions(
            ui,
            row_rect,
            actions_rect,
            group_id,
            focused,
            frozen,
            cap.is_some(),
            protected,
        );
    }
}

/// settings dialog
pub fn settings_dialog(ui: &mut Ui, open: &mut bool) {
    if !*open {
        return;
    }

    let _close = false;
    egui::Window::new("Settings")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ui.ctx(), |ui| {
            ui.set_min_width(500.0);
            ui.set_max_width(600.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(8.0);

                ui.label(
                    RichText::new("When memory gets tight")
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                let mut ask_mode_sel = "Act automatically".to_string();
                egui::ComboBox::from_id_salt("ask_mode")
                    .selected_text(&ask_mode_sel)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ask_mode_sel, "Ask me".to_string(), "Ask me");
                        ui.selectable_value(
                            &mut ask_mode_sel,
                            "Act automatically".to_string(),
                            "Act automatically",
                        );
                        ui.selectable_value(
                            &mut ask_mode_sel,
                            "Only tell me".to_string(),
                            "Only tell me",
                        );
                    });
                ui.add_space(16.0);

                ui.label(
                    RichText::new("Background app threshold")
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Alert when an app exceeds this percentage of total memory")
                        .size(13.0)
                        .color(theme::MUTED),
                );
                let mut threshold = 20;
                ui.add(
                    egui::Slider::new(&mut threshold, 5..=50)
                        .text("%")
                        .suffix("%"),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Apps that would trigger: (live preview needs SQLite)")
                        .size(13.0)
                        .color(theme::MUTED),
                );
                ui.add_space(16.0);

                ui.label(
                    RichText::new("Standby delays")
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                let mut idle_min = 2;
                let mut standby_min = 10;
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Slider::new(&mut idle_min, 1..=30)
                            .text("Idle minutes")
                            .suffix(" min"),
                    );
                    ui.add_space(16.0);
                    ui.add(
                        egui::Slider::new(&mut standby_min, 5..=60)
                            .text("Standby minutes")
                            .suffix(" min"),
                    );
                });
                ui.add_space(16.0);

                ui.label(
                    RichText::new("Notifications")
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                let mut notify = true;
                ui.checkbox(&mut notify, "Enable notifications");
                ui.button("Send test notification").clicked();
                ui.add_space(16.0);

                ui.label(
                    RichText::new("Text size")
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                let mut text_size = 14;
                ui.add(
                    egui::Slider::new(&mut text_size, 13..=18)
                        .text("Base text size")
                        .suffix(" px"),
                );
                ui.add_space(16.0);

                ui.label(
                    RichText::new("Hooks")
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Custom scripts in")
                            .size(13.0)
                            .color(theme::MUTED),
                    );
                    ui.label(
                        RichText::new("~/.config/trim/hooks/")
                            .size(13.0)
                            .monospace()
                            .color(theme::TEXT),
                    );
                });
                if ui.button("Open hooks folder").clicked() {
                    let _ = std::process::Command::new("xdg-open")
                        .arg("/home/deepakroy/.config/trim/hooks")
                        .status();
                }
                ui.add_space(16.0);

                ui.separator();
                ui.add_space(8.0);
                if ui.button("Close").clicked() {}
            });
        });
}
