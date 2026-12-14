// Row action buttons, drawn inside the reserved actions rectangle.

use egui::{Align2, FontId, Rect, Sense, Stroke, Ui, Vec2};

use crate::theme::Theme;

/// Per-window UI state that outlives a frame: the open More menu and the
/// rows whose processes drawer is expanded.
#[derive(Default)]
pub struct RowActionState {
    pub menu: Option<MenuState>,
    pub expanded: std::collections::HashSet<String>,
}

#[derive(Clone)]
pub struct MenuState {
    pub group_id: String,
    pub anchor: Rect,
    pub protected: bool,
}

/// Draw the buttons for a row. The rectangle is reserved in every row, so
/// nothing moves when the buttons appear.
#[allow(clippy::too_many_arguments)]
pub fn draw_hover_actions(
    ui: &mut Ui,
    row_rect: Rect,
    actions_rect: Rect,
    group_id: &str,
    focused: bool,
    frozen: bool,
    has_cap: bool,
    protected: bool,
    theme: &Theme,
    state: &mut RowActionState,
) {
    let btn_height = 28.0;
    let padding = 12.0;
    let gap = 8.0;
    let y = row_rect.center().y - btn_height / 2.0;
    let mut x = actions_rect.min.x;

    let gid = group_id.to_string();
    let run = |args: &[&str]| {
        let gid = gid.clone();
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        move || {
            let mut cmd = std::process::Command::new("trim");
            cmd.arg(&args[0]).arg(&gid);
            for extra in &args[1..] {
                cmd.arg(extra);
            }
            let _ = cmd.status();
        }
    };

    let menu_open = state
        .menu
        .as_ref()
        .map(|m| m.group_id == group_id)
        .unwrap_or(false);

    let mut actions: Vec<(&str, Box<dyn FnOnce()>)> = Vec::new();
    if focused || protected {
        actions.push(("More", Box::new(|| {})));
    } else if frozen {
        actions.push(("Wake", Box::new(run(&["wake"]))));
        actions.push(("Close", Box::new(run(&["close"]))));
        actions.push(("More", Box::new(|| {})));
    } else if has_cap {
        actions.push(("Remove cap", Box::new(run(&["unwrap"]))));
        actions.push(("Freeze", Box::new(run(&["freeze"]))));
        actions.push(("Close", Box::new(run(&["close"]))));
        actions.push(("More", Box::new(|| {})));
    } else {
        actions.push(("Limit", Box::new(run(&["limit", "2GiB"]))));
        actions.push(("Freeze", Box::new(run(&["freeze"]))));
        actions.push(("Close", Box::new(run(&["close"]))));
        actions.push(("More", Box::new(|| {})));
    }

    for (label, on_click) in actions {
        let text_width = ui
            .painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(13.0), theme.text)
            .size()
            .x;
        let btn_width = text_width + 2.0 * padding;
        if x + btn_width > actions_rect.max.x {
            break;
        }
        let btn_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(btn_width, btn_height));
        let response = ui.allocate_rect(btn_rect, Sense::click());

        let bg = if response.hovered() || (label == "More" && menu_open) {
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
            btn_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(13.0),
            theme.text,
        );
        if response.clicked() {
            if label == "More" {
                state.menu = Some(MenuState {
                    group_id: group_id.to_string(),
                    anchor: btn_rect,
                    protected,
                });
            } else {
                on_click();
            }
            ui.ctx().request_repaint();
        }
        x += btn_width + gap;
    }

    if menu_open {
        draw_more_menu(ui, state, theme);
    }

    if state.expanded.contains(group_id) {
        draw_processes(ui, group_id, theme);
    }
}

fn draw_more_menu(ui: &mut Ui, state: &mut RowActionState, theme: &Theme) {
    let Some(menu) = state.menu.clone() else {
        return;
    };
    let gid = menu.group_id.clone();
    let anchor = menu.anchor;
    let mut close = false;

    egui::Area::new(egui::Id::new(("more-menu", &gid)))
        .fixed_pos(egui::pos2(anchor.min.x, anchor.max.y + 4.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::default()
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.set_min_width(200.0);
                    if item(ui, "Show processes", theme).clicked() {
                        if state.expanded.contains(&gid) {
                            state.expanded.remove(&gid);
                        } else {
                            state.expanded.insert(gid.clone());
                        }
                        close = true;
                    }
                    if item(ui, "Force quit now", theme).clicked() {
                        let _ = std::process::Command::new("trim")
                            .args(["close", &gid])
                            .status();
                        close = true;
                    }
                    if item(ui, "Copy details", theme).clicked() {
                        copy_details(&gid);
                        close = true;
                    }
                    if item(ui, "Always protect", theme).clicked() {
                        run_trim(&["protect", &gid]);
                        close = true;
                    }
                    if item(ui, "Never touch", theme).clicked() {
                        run_trim(&["never-touch", &gid]);
                        close = true;
                    }
                });
        });

    // click outside or Escape closes the menu
    let clicked_elsewhere = ui.ctx().input(|i| i.pointer.any_click()) && !ui.rect_contains_pointer(anchor);
    let escape = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
    if close || escape || clicked_elsewhere {
        state.menu = None;
    }
}

fn item(ui: &mut Ui, label: &str, theme: &Theme) -> egui::Response {
    let response = ui.add_sized(
        [ui.available_width(), 28.0],
        egui::Button::new(egui::RichText::new(label).size(13.0).color(theme.text))
            .fill(egui::Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(6)),
    );
    response
}

fn run_trim(args: &[&str]) {
    let _ = std::process::Command::new("trim").args(args).status();
}

fn copy_details(group_id: &str) {
    let Some(sample) = trim_client::fetch("sample") else {
        return;
    };
    let Some(group) = sample["app_groups"]
        .as_array()
        .and_then(|groups| groups.iter().find(|g| g["group_id"].as_str() == Some(group_id)))
    else {
        return;
    };
    let text = serde_json::to_string_pretty(group).unwrap_or_default();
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

fn draw_processes(ui: &mut Ui, group_id: &str, theme: &Theme) {
    let Some(sample) = trim_client::fetch("sample") else {
        return;
    };
    let Some(group) = sample["app_groups"]
        .as_array()
        .and_then(|groups| groups.iter().find(|g| g["group_id"].as_str() == Some(group_id)))
    else {
        return;
    };
    let Some(members) = group["members"].as_array() else {
        return;
    };
    for member in members {
        let name = member["name"].as_str().unwrap_or("");
        let pid = member["pid"].as_u64().unwrap_or(0);
        let pss = member["pss_kb"].as_u64().unwrap_or(0);
        ui.horizontal(|ui| {
            ui.add_space(38.0);
            ui.label(
                egui::RichText::new(format!("{name}  pid {pid}  {}", crate::pages::mib(pss)))
                    .size(13.0)
                    .color(theme.muted),
            );
        });
    }
}