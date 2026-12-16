// Overview: total line, properties, memory bar, marks, plan, app list.

use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Ui, Vec2};
use serde_json::Value;

use crate::columns::{overview_columns, Column, ColumnLayout, HEADER_HEIGHT, OVERVIEW_ROW_HEIGHT};
use crate::theme::Theme;
use crate::ui::{self as row_actions, RowActionState};

use super::{draw_text, is_system_service, mib};

pub fn overview(ui: &mut Ui, sample: &Value, theme: &Theme, state: &mut RowActionState) {
    let total = sample["mem"]["total_kb"].as_u64().unwrap_or(0);
    let available = sample["mem"]["available_kb"].as_u64().unwrap_or(0);
    let used = total.saturating_sub(available);
    let groups = sample["app_groups"].as_array().cloned().unwrap_or_default();

    // total line: both texts share one baseline
    let (line_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    // count the big number toward its value instead of swapping it
    let now = std::time::Instant::now();
    let anim = state
        .total_anim
        .entry("total".to_string())
        .or_insert_with(|| crate::motion::Anim::new(used as f32));
    anim.set_target(used as f32, now);
    if anim.is_animating(now) {
        ui.ctx().request_repaint();
    }
    let shown = anim.value(now).max(0.0) as u64;
    let painter = ui.painter();
    let big = painter.layout_no_wrap(mib(shown), FontId::proportional(40.0), theme.text);
    let small = painter.layout_no_wrap(
        format!("of {} in use", mib(total)),
        FontId::proportional(15.0),
        theme.muted,
    );
    // ascent is roughly 80 percent of the line box for both sizes
    let baseline = line_rect.min.y + big.size().y * 0.8;
    painter.galley(
        egui::pos2(line_rect.min.x, baseline - big.size().y * 0.8),
        big.clone(),
        theme.text,
    );
    painter.galley(
        egui::pos2(
            line_rect.min.x + big.size().x + 8.0,
            baseline - small.size().y * 0.8,
        ),
        small,
        theme.muted,
    );
    ui.add_space(8.0);

    properties_row(ui, sample, theme);
    ui.add_space(20.0);

    memory_bar(ui, total, &groups, theme, state);
    ui.add_space(8.0);

    marks_row(ui, available, total, &groups, theme);
    ui.add_space(24.0);

    plan_block(ui, theme);
    ui.add_space(24.0);

    app_list(ui, &groups, theme, state);
}

fn properties_row(ui: &mut Ui, sample: &Value, theme: &Theme) {
    let total = sample["mem"]["total_kb"].as_u64().unwrap_or(0);
    let available = sample["mem"]["available_kb"].as_u64().unwrap_or(total);
    let pressure = sample["pressure"]["some_avg10"].as_f64().unwrap_or(0.0);
    let stalls = sample["stall_s"].as_u64().unwrap_or(0);
    let temp = sample["cpu"]["temp_c"].as_f64();
    let cpu = sample["cpu"]["usage_percent"].as_f64().unwrap_or(0.0);
    let swap_total = sample["mem"]["swap_total_kb"].as_u64().unwrap_or(0);
    let swap_free = sample["mem"]["swap_free_kb"].as_u64().unwrap_or(swap_total);
    let swap_used = swap_total.saturating_sub(swap_free);

    let (pressure_label, pressure_color) = if pressure < 5.0 {
        ("Calm", theme.muted)
    } else if pressure < 15.0 {
        ("Rising", theme.warning)
    } else {
        ("High", theme.danger)
    };
    let temp_color = match temp {
        Some(t) if t > 92.0 => theme.danger,
        Some(t) if t > 85.0 => theme.warning,
        _ => theme.text,
    };

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        prop(ui, "Available", mib(available), theme.text, theme);
        prop(
            ui,
            "Memory pressure",
            format!("{pressure_label}, {pressure:.1}%"),
            pressure_color,
            theme,
        );
        prop(
            ui,
            "Swap",
            format!("{} of {}", mib(swap_used), mib(swap_total)),
            theme.text,
            theme,
        );
        prop(ui, "CPU", format!("{cpu:.0}%"), theme.text, theme);
        if let Some(t) = temp {
            prop(ui, "Temperature", format!("{t:.0} °C"), temp_color, theme);
        }
        prop(ui, "Stalls", format!("{stalls} s"), theme.text, theme);
    });
}

fn prop(ui: &mut Ui, label: &str, value: String, color: egui::Color32, theme: &Theme) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(RichText::new(label).size(14.0).color(theme.muted));
        ui.label(RichText::new(value).size(14.0).strong().color(color));
    });
}

fn memory_bar(
    ui: &mut Ui,
    total: u64,
    groups: &[Value],
    theme: &Theme,
    state: &mut RowActionState,
) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, theme.raised);
    let scale = rect.width() / total.max(1) as f32;
    const GAP: f32 = 2.0;
    const MIN_W: f32 = 3.0;

    // targets: focused first, then the largest named apps, then other apps
    let mut targets: Vec<(String, u64, Color32, String)> = Vec::new();
    if let Some(group) = groups
        .iter()
        .find(|g| g["focused"].as_bool().unwrap_or(false))
    {
        let name = group["name"].as_str().unwrap_or("").to_string();
        targets.push((
            name.clone(),
            group["pss_kb"].as_u64().unwrap_or(0),
            theme.text,
            state_text(group),
        ));
    }
    let mut named: Vec<&Value> = groups
        .iter()
        .filter(|g| !g["focused"].as_bool().unwrap_or(false))
        .filter(|g| (g["pss_kb"].as_u64().unwrap_or(0) as f64 / total as f64) >= 0.012)
        .collect();
    named.sort_by_key(|g| std::cmp::Reverse(g["pss_kb"].as_u64().unwrap_or(0)));
    let named_count = named.len().min(9);
    let other_groups = &named[named_count..];
    let other_kb: u64 = other_groups
        .iter()
        .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
        .sum();
    for (idx, group) in named[..named_count].iter().enumerate() {
        let name = group["name"].as_str().unwrap_or("").to_string();
        targets.push((
            name.clone(),
            group["pss_kb"].as_u64().unwrap_or(0),
            theme.app_color(&name, idx),
            state_text(group),
        ));
    }
    if other_kb > 0 {
        targets.push((
            format!("Other apps ({})", other_groups.len()),
            other_kb,
            theme.other_apps,
            String::new(),
        ));
    }

    // spring the widths toward the targets
    let now = std::time::Instant::now();
    let mut animating = false;
    let mut draw: Vec<(String, f32, Color32, u64, String)> = Vec::new();
    for (name, kb, color, st) in &targets {
        let target = (*kb as f32 * scale).max(MIN_W);
        let anim = state
            .bar_widths
            .entry(name.clone())
            .or_insert_with(|| crate::motion::Anim::new(target));
        anim.set_target(target, now);
        let w = anim.value(now);
        if anim.is_animating(now) {
            animating = true;
        }
        draw.push((name.clone(), w, *color, *kb, st.clone()));
    }
    if animating {
        ui.ctx().request_repaint();
    }

    // wipe the bar in the first time it is drawn
    let wipe_start = *state.bar_start.get_or_insert(now);
    let wipe = crate::motion::soft(now.duration_since(wipe_start).as_secs_f32() / 0.6);
    if wipe < 1.0 {
        ui.ctx().request_repaint();
    }
    let painter = painter.with_clip_rect(Rect::from_min_max(
        rect.min,
        egui::pos2(rect.min.x + rect.width() * wipe, rect.max.y),
    ));

    // draw and detect hover per segment
    let pointer = ui.ctx().pointer_latest_pos();
    let mut x = rect.min.x;
    let mut hovered_segment: Option<String> = None;
    let mut clicked_segment: Option<String> = None;
    for (name, w, color, kb, st) in &draw {
        if x + w > rect.max.x {
            break;
        }
        let part = Rect::from_min_size(
            egui::pos2(x, rect.min.y + 1.0),
            Vec2::new(*w, rect.height() - 2.0),
        );
        let dim = state
            .hovered_app
            .as_ref()
            .map(|h| h != name)
            .unwrap_or(false);
        let fill = if dim {
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 128)
        } else {
            *color
        };
        painter.rect_filled(part, 4.0, fill);
        // full name, then the first word, then nothing - never a clipped label
        let font = FontId::proportional(13.0);
        let fits = |label: &str| {
            !label.is_empty()
                && painter
                    .layout_no_wrap(label.to_string(), font.clone(), fill)
                    .size()
                    .x
                    + 16.0
                    <= part.width()
        };
        let short = name.split_whitespace().next().unwrap_or("");
        let label = if fits(name) {
            name
        } else if fits(short) {
            short
        } else {
            ""
        };
        if !label.is_empty() {
            painter.text(
                part.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                contrast_text(fill),
            );
        }
        if pointer.map(|p| part.contains(p)).unwrap_or(false) {
            hovered_segment = Some(name.clone());
            if response.clicked() {
                clicked_segment = Some(name.clone());
            }
            let lines = [
                name.clone(),
                format!(
                    "{} ({:.0}% of RAM)",
                    mib(*kb),
                    *kb as f64 / total as f64 * 100.0
                ),
                st.clone(),
            ];
            tooltip(&painter, rect, pointer.unwrap(), &lines, theme);
        }
        x += w + GAP;
    }

    // free space hatched to the right edge
    let free = rect.max.x - x;
    if free > 0.0 {
        hatched(&painter, rect, x, free, theme);
    }

    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.0, theme.line),
        egui::StrokeKind::Middle,
    );

    // accessible summary for the whole bar
    let summary = draw
        .iter()
        .map(|(name, _, _, kb, _)| format!("{name} {}", mib(*kb)))
        .collect::<Vec<_>>()
        .join(", ");
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Image,
            true,
            format!("memory bar, {} in total: {summary}", mib(total)),
        )
    });

    // row and segment highlight each other
    if let Some(name) = clicked_segment {
        state.scroll_to = Some(name);
    }
    state.hovered_app = hovered_segment;
}

fn tooltip(
    painter: &egui::Painter,
    bar: Rect,
    pointer: egui::Pos2,
    lines: &[String],
    theme: &Theme,
) {
    let font = FontId::proportional(13.0);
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
    let mut x = pointer.x - w / 2.0;
    x = x.clamp(bar.min.x, (bar.max.x - w).max(bar.min.x));
    let rect = Rect::from_min_size(egui::pos2(x, bar.min.y - h - 6.0), Vec2::new(w, h));
    painter.rect_filled(rect, 8.0, theme.raised);
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(1.0, theme.line),
        egui::StrokeKind::Middle,
    );
    for (i, line) in lines.iter().enumerate() {
        painter.text(
            egui::pos2(rect.min.x + 10.0, rect.min.y + 6.0 + i as f32 * 18.0),
            Align2::LEFT_TOP,
            line,
            font.clone(),
            theme.text,
        );
    }
}

fn contrast_text(bg: egui::Color32) -> egui::Color32 {
    let l = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if l > 140.0 {
        egui::Color32::from_rgb(0x11, 0x11, 0x13)
    } else {
        egui::Color32::from_rgb(0xf2, 0xf2, 0xf3)
    }
}

fn hatched(painter: &egui::Painter, rect: Rect, x: f32, width: f32, theme: &Theme) {
    let part = Rect::from_min_size(
        egui::pos2(x, rect.min.y + 1.0),
        Vec2::new(width, rect.height() - 2.0),
    );
    let stroke = egui::Stroke::new(1.0, theme.line);
    let spacing = 8.0;
    let mut cx = part.min.x - part.height();
    while cx < part.max.x {
        let p0 = egui::pos2(cx.max(part.min.x), part.max.y);
        let p1 = egui::pos2((cx + part.height()).min(part.max.x), part.min.y);
        painter.line_segment([p0, p1], stroke);
        cx += spacing;
    }
}

fn marks_row(ui: &mut Ui, available: u64, total: u64, groups: &[Value], theme: &Theme) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let scale = rect.width() / total.max(1) as f32;

    // cap markers: 2px line in the text color plus a small label
    let mut label_x = 0.0_f32;
    for group in groups {
        let Some(cap) = group["cap_bytes"].as_u64() else {
            continue;
        };
        let x = rect.min.x + (cap / 1024) as f32 * scale;
        if x > rect.max.x - 2.0 {
            continue;
        }
        painter.line_segment(
            [egui::pos2(x, rect.min.y), egui::pos2(x, rect.max.y)],
            egui::Stroke::new(2.0, theme.text),
        );
        let label = format!(
            "{} cap {}",
            group["name"].as_str().unwrap_or(""),
            mib(cap / 1024)
        );
        // beside the marker, vertically centered: the row is too short for
        // a label underneath and it used to be clipped
        let lx = (x + 4.0).max(label_x);
        if lx + 140.0 < rect.max.x - 150.0 {
            painter.text(
                egui::pos2(lx, rect.center().y),
                Align2::LEFT_CENTER,
                &label,
                FontId::proportional(13.0),
                theme.muted,
            );
            label_x = lx + label.len() as f32 * 7.0;
        }
    }

    painter.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        format!("{} available", mib(available)),
        FontId::proportional(14.0),
        theme.muted,
    );
}

fn plan_block(ui: &mut Ui, theme: &Theme) {
    ui.label(
        RichText::new("If memory gets tight")
            .size(15.0)
            .strong()
            .color(theme.text),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new("Nothing needed right now.")
            .size(14.0)
            .color(theme.muted),
    );
}

/// One group header plus its rows.
fn group_header(ui: &mut Ui, title: &str, theme: &Theme) {
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    draw_text(
        ui,
        title,
        rect,
        Align2::LEFT_CENTER,
        FontId::proportional(14.0),
        theme.muted,
    );
}

fn app_list(ui: &mut Ui, groups: &[Value], theme: &Theme, state: &mut RowActionState) {
    let total_kb: u64 = groups
        .iter()
        .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
        .sum::<u64>()
        .max(1);

    let mut focused = Vec::new();
    let mut standby = Vec::new();
    let mut throttled = Vec::new();
    let mut background = Vec::new();
    for group in groups {
        if group["focused"].as_bool().unwrap_or(false) {
            focused.push(group.clone());
        } else if group["frozen"].as_bool().unwrap_or(false) {
            standby.push(group.clone());
        } else if group["cap_bytes"].as_u64().is_some() {
            throttled.push(group.clone());
        } else {
            background.push(group.clone());
        }
    }

    // Other apps: small apps and system services merge into one row at the end.
    let other: Vec<&Value> = background
        .iter()
        .filter(|g| {
            let kb = g["pss_kb"].as_u64().unwrap_or(0);
            (kb as f64 / total_kb as f64) < 0.012 || is_system_service(g)
        })
        .collect();
    let other_count = other.len();
    let other_kb: u64 = other
        .iter()
        .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
        .sum();
    let background: Vec<Value> = background
        .into_iter()
        .filter(|g| {
            let kb = g["pss_kb"].as_u64().unwrap_or(0);
            !((kb as f64 / total_kb as f64) < 0.012 || is_system_service(g))
        })
        .collect();

    let (cols, rects) = layout(ui);
    let width = ui.available_width();
    header(ui, &cols, &rects, width, theme);

    // replay the entrance when the set of apps changes
    let key: String = groups
        .iter()
        .filter_map(|g| g["name"].as_str())
        .collect::<Vec<_>>()
        .join("|");
    if key != state.list_key {
        state.list_key = key;
        state.list_start = Some(std::time::Instant::now());
    }

    let mut entrance_index = 0usize;

    // Other apps is the last row of Background, never a second group header.
    let mut background = background;
    if other_count > 0 {
        background.push(serde_json::json!({
            "name": format!("Other apps ({other_count})"),
            "pss_kb": other_kb,
            "focused": false,
            "frozen": false,
            "protected": true,
            "cpu_percent": 0.0,
        }));
    }

    render_group(
        ui,
        "In focus",
        &focused,
        &cols,
        &rects,
        width,
        theme,
        state,
        &mut entrance_index,
    );
    render_group(
        ui,
        "On standby",
        &standby,
        &cols,
        &rects,
        width,
        theme,
        state,
        &mut entrance_index,
    );
    render_group(
        ui,
        "Throttled",
        &throttled,
        &cols,
        &rects,
        width,
        theme,
        state,
        &mut entrance_index,
    );
    render_group(
        ui,
        "Background",
        &background,
        &cols,
        &rects,
        width,
        theme,
        state,
        &mut entrance_index,
    );
}

fn layout(ui: &mut Ui) -> (Vec<Column>, Vec<Rect>) {
    ColumnLayout::new(overview_columns()).calculate(ui.available_width())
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

#[allow(clippy::too_many_arguments)]
fn render_group(
    ui: &mut Ui,
    title: &str,
    groups: &[Value],
    cols: &[Column],
    rects: &[Rect],
    width: f32,
    theme: &Theme,
    state: &mut RowActionState,
    index: &mut usize,
) {
    if groups.is_empty() {
        return;
    }
    group_header(ui, title, theme);
    for group in groups {
        let other = group["name"]
            .as_str()
            .unwrap_or("")
            .starts_with("Other apps");
        row(ui, group, cols, rects, width, theme, other, state, *index);
    }
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    group: &Value,
    cols: &[Column],
    rects: &[Rect],
    width: f32,
    theme: &Theme,
    other: bool,
    state: &mut RowActionState,
    index: usize,
) {
    let name = group["name"].as_str().unwrap_or("");
    let focused = group["focused"].as_bool().unwrap_or(false);
    let _frozen = group["frozen"].as_bool().unwrap_or(false);
    let _protected = group["protected"].as_bool().unwrap_or(false);
    let _cap = group["cap_bytes"].as_u64();
    let is_sys = is_system_service(group);
    let _group_id = group["group_id"].as_str().unwrap_or("").to_string();

    let (row_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, OVERVIEW_ROW_HEIGHT), Sense::hover());
    // geometric hover: a child button taking the pointer must not hide the buttons
    let hovered = ui.rect_contains_pointer(row_rect);
    if hovered {
        ui.painter().rect_filled(row_rect, 0.0, theme.hover);
    }

    if std::env::var("TRIM_LAYOUT_DEBUG").is_ok() {
        let cells: Vec<String> = cols
            .iter()
            .zip(rects.iter())
            .map(|(c, r)| format!("{}={:.0}..{:.0}", c.id, r.min.x, r.max.x))
            .collect();
        eprintln!(
            "row name={name:?} focused={focused} rect={:.0}..{:.0} {}",
            row_rect.min.x,
            row_rect.max.x,
            cells.join(" ")
        );
    }

    // staggered entrance: fade and rise, replayed when the list changes
    let now = std::time::Instant::now();
    let elapsed = state
        .list_start
        .map(|t| now.duration_since(t).as_secs_f32())
        .unwrap_or(1.0);
    let p = ((elapsed - index as f32 * 0.03) / 0.28).clamp(0.0, 1.0);
    let alpha = if crate::motion::reduced_motion() {
        1.0
    } else {
        crate::motion::expo(p)
    };
    let rise = (1.0 - crate::motion::soft(p)) * 8.0;
    if p < 1.0 {
        ui.ctx().request_repaint();
    }

    // reflow: when the row's place changes, glide from where it was drawn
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

    ui.multiply_opacity(alpha);
    let row_rect = row_rect.translate(Vec2::new(0.0, rise + reflow));

    for (col, rect) in cols.iter().zip(rects.iter()) {
        let cell = Rect::from_min_size(
            egui::pos2(row_rect.min.x + rect.min.x, row_rect.min.y),
            Vec2::new(rect.width(), OVERVIEW_ROW_HEIGHT),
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
            "state" => {
                let closing = crate::ui::closing_phase(state, name);
                let target = match &closing {
                    Some((phase, progress)) => {
                        // progress line under the row for the close in flight
                        let line = Rect::from_min_size(
                            egui::pos2(cell.min.x, row_rect.max.y - 3.0),
                            Vec2::new(cell.width() * progress, 2.0),
                        );
                        ui.painter()
                            .rect_filled(line, 1.0, theme.text.gamma_multiply(0.6));
                        phase.to_string()
                    }
                    None => state_text(group),
                };
                // crossfade when the text changes instead of a hard swap
                let now = std::time::Instant::now();
                let entry = state
                    .state_texts
                    .entry(name.to_string())
                    .or_insert_with(|| {
                        (
                            target.clone(),
                            target.clone(),
                            now - std::time::Duration::from_secs(1),
                        )
                    });
                if entry.1 != target {
                    *entry = (entry.1.clone(), target, now);
                }
                let p = if crate::motion::reduced_motion() {
                    1.0
                } else {
                    crate::motion::soft(
                        (now.duration_since(entry.2).as_secs_f32() / 0.28).clamp(0.0, 1.0),
                    )
                };
                if p < 1.0 {
                    ui.ctx().request_repaint();
                    draw_text(
                        ui,
                        &entry.0,
                        cell,
                        Align2::LEFT_CENTER,
                        FontId::proportional(13.0),
                        theme.muted.gamma_multiply(1.0 - p),
                    );
                }
                draw_text(
                    ui,
                    &entry.1,
                    cell,
                    Align2::LEFT_CENTER,
                    FontId::proportional(13.0),
                    if closing.is_some() {
                        theme.text
                    } else {
                        theme.muted
                    }
                    .gamma_multiply(p.max(0.01)),
                );
            }
            "memory" => {
                draw_text(
                    ui,
                    &mib(group["pss_kb"].as_u64().unwrap_or(0)),
                    cell,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme.text,
                );
            }
            "cpu" => {
                let cpu = group["cpu_percent"].as_f64().unwrap_or(0.0);
                draw_text(
                    ui,
                    &format!("{cpu:.0}%"),
                    cell,
                    Align2::RIGHT_CENTER,
                    FontId::monospace(13.0),
                    theme.muted,
                );
            }
            _ => {}
        }
    }

    // actions in the reserved rectangle, only on hover
    if hovered && !other && !is_sys {
        let actions_rect = Rect::from_min_size(
            egui::pos2(row_rect.min.x + width - 220.0, row_rect.min.y),
            Vec2::new(220.0, OVERVIEW_ROW_HEIGHT),
        );
        row_actions::draw_hover_actions(ui, row_rect, actions_rect, group, theme, state);
    }
}

pub fn state_text(group: &Value) -> String {
    let mut state = Vec::new();
    if group["focused"].as_bool().unwrap_or(false) {
        state.push("In focus, protected".to_string());
    }
    if group["frozen"].as_bool().unwrap_or(false) {
        state.push("On standby".to_string());
    }
    if let Some(cap) = group["cap_bytes"].as_u64() {
        state.push(format!("Capped at {}", mib(cap)));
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
