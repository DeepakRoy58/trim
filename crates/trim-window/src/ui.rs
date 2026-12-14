// Row action buttons, drawn inside the reserved actions rectangle.

use egui::{Align2, FontId, Rect, Sense, Stroke, Ui, Vec2};
use serde_json::Value;
use std::time::Instant;

use crate::theme::Theme;

/// Per-window UI state that outlives a frame: the open More menu, the rows
/// whose processes drawer is expanded, and the last toast.
#[derive(Default)]
pub struct RowActionState {
    pub menu: Option<MenuState>,
    pub expanded: std::collections::HashSet<String>,
    pub toast: Option<(String, Instant)>,
    pub icons: crate::icons::IconCache,
    pub behavior_menu: Option<String>,
    /// visible time range on the timeline, unix ms
    pub timeline_range: Option<(f64, f64)>,
}

impl RowActionState {
    pub fn say(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now()));
    }

    pub fn live_toast(&self) -> Option<&str> {
        self.toast
            .as_ref()
            .filter(|(_, at)| at.elapsed().as_secs() < 10)
            .map(|(m, _)| m.as_str())
    }
}

#[derive(Clone)]
pub struct MenuState {
    pub group_id: String,
    pub anchor: Rect,
    pub protected: bool,
}

fn pids_of(group: &Value) -> Vec<u32> {
    group["pids"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|p| p.as_u64())
                .map(|p| p as u32)
                .collect()
        })
        .unwrap_or_default()
}

/// Draw the buttons for a row. The rectangle is reserved in every row, so
/// nothing moves when the buttons appear. Actions call the trim-control
/// effectors directly; the result sentence goes to the toast.
pub fn draw_hover_actions(
    ui: &mut Ui,
    row_rect: Rect,
    actions_rect: Rect,
    group: &Value,
    theme: &Theme,
    state: &mut RowActionState,
) {
    let name = group["name"].as_str().unwrap_or("");
    let group_id = group["group_id"].as_str().unwrap_or("").to_string();
    let focused = group["focused"].as_bool().unwrap_or(false);
    let frozen = group["frozen"].as_bool().unwrap_or(false);
    let protected = group["protected"].as_bool().unwrap_or(false);
    let has_cap = group["cap_bytes"].as_u64().is_some();
    let is_sys = trim_core::protected::is_protected(name);
    let pids = pids_of(group);

    let btn_height = 28.0;
    let padding = 12.0;
    let gap = 8.0;
    let y = row_rect.center().y - btn_height / 2.0;
    // 8px breathing room between the last data column and the buttons
    let mut x = actions_rect.min.x + 8.0;

    let menu_open = state
        .menu
        .as_ref()
        .map(|m| m.group_id == group_id)
        .unwrap_or(false);

    #[derive(Clone)]
    enum Act {
        Wake,
        Freeze,
        Close,
        Limit,
        Uncap,
        More,
    }

    let mut actions: Vec<(&str, Act)> = Vec::new();
    if focused || protected || is_sys {
        actions.push(("More", Act::More));
    } else if frozen {
        actions.push(("Wake", Act::Wake));
        actions.push(("Close", Act::Close));
        actions.push(("More", Act::More));
    } else if has_cap {
        actions.push(("Remove cap", Act::Uncap));
        actions.push(("Freeze", Act::Freeze));
        actions.push(("Close", Act::Close));
        actions.push(("More", Act::More));
    } else {
        actions.push(("Limit", Act::Limit));
        actions.push(("Freeze", Act::Freeze));
        actions.push(("Close", Act::Close));
        actions.push(("More", Act::More));
    }

    for (label, act) in actions {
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
        let response = ui
            .allocate_rect(btn_rect, Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        let bg = if response.hovered() || (matches!(act, Act::More) && menu_open) {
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
        // nudge down so capital letters look vertically centered
        ui.painter().text(
            btn_rect.center() + egui::vec2(0.0, 1.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(13.0),
            theme.text,
        );
        if response.clicked() {
            let root = pids.first().copied().unwrap_or(0);
            let sentence = match act {
                Act::Wake => match trim_control::resume(&group_id) {
                    Ok(()) => format!("Woke {name}."),
                    Err(e) => format!("{name} would not wake: {e}"),
                },
                Act::Freeze => match trim_control::freeze(&group_id, &pids) {
                    Ok(()) => format!("Froze {name}."),
                    Err(e) => format!("{name} would not freeze: {e}"),
                },
                Act::Close => match trim_control::quit(&group_id, root, &pids) {
                    Ok(()) => format!("Closed {name}."),
                    Err(e) => format!("{name} would not close: {e}"),
                },
                Act::Limit => match trim_control::limit(&group_id, &pids, 2 * 1024 * 1024 * 1024) {
                    Ok(bytes) => format!("Capped {name} at {}.", crate::pages::mib(bytes / 1024)),
                    Err(e) => format!("{name} could not be capped: {e}"),
                },
                Act::Uncap => match trim_control::remove_limit(&group_id) {
                    Ok(()) => format!("Removed the cap on {name}."),
                    Err(e) => format!("{name} cap could not be removed: {e}"),
                },
                Act::More => {
                    state.menu = Some(MenuState {
                        group_id: group_id.clone(),
                        anchor: btn_rect,
                        protected,
                    });
                    String::new()
                }
            };
            if !sentence.is_empty() {
                state.say(sentence);
            }
            ui.ctx().request_repaint();
        }
        x += btn_width + gap;
    }

    if menu_open {
        draw_more_menu(ui, state, theme);
    }

    if state.expanded.contains(&group_id) {
        draw_processes(ui, &group_id, theme);
    }
}

fn draw_more_menu(ui: &mut Ui, state: &mut RowActionState, theme: &Theme) {
    let Some(menu) = state.menu.clone() else {
        return;
    };
    let gid = menu.group_id.clone();
    let anchor = menu.anchor;
    let mut close = false;

    egui::Area::new(ui.make_persistent_id(("more-menu", gid.clone())))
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
                        let pids = current_pids(&gid);
                        let root = pids.first().copied().unwrap_or(0);
                        let sentence = match trim_control::quit(&gid, root, &pids) {
                            Ok(()) => "Force quit done.".to_string(),
                            Err(e) => format!("Force quit failed: {e}"),
                        };
                        state.say(sentence);
                        close = true;
                    }
                    if item(ui, "Copy details", theme).clicked() {
                        copy_details(&gid);
                        state.say("Details copied.");
                        close = true;
                    }
                });
        });

    // click outside or Escape closes the menu
    let clicked_elsewhere =
        ui.ctx().input(|i| i.pointer.any_click()) && !ui.rect_contains_pointer(anchor);
    let escape = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
    if close || escape || clicked_elsewhere {
        state.menu = None;
    }
}

fn item(ui: &mut Ui, label: &str, theme: &Theme) -> egui::Response {
    ui.add_sized(
        [ui.available_width(), 28.0],
        egui::Button::new(egui::RichText::new(label).size(13.0).color(theme.text))
            .fill(egui::Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(6)),
    )
}

fn find_group(group_id: &str) -> Option<Value> {
    let sample = trim_client::fetch("sample")?;
    sample["app_groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|g| g["group_id"].as_str() == Some(group_id))
        })
        .cloned()
}

fn current_pids(group_id: &str) -> Vec<u32> {
    find_group(group_id)
        .map(|g| pids_of(&g))
        .unwrap_or_default()
}

fn copy_details(group_id: &str) {
    let Some(group) = find_group(group_id) else {
        return;
    };
    let text = serde_json::to_string_pretty(&group).unwrap_or_default();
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
    let Some(group) = find_group(group_id) else {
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
