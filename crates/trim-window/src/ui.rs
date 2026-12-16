// Row action buttons and their popovers, drawn inside the reserved actions
// rectangle. Limit and Freeze open a popover with live numbers; every click is
// logged as click / request / reply.

use egui::{Align2, FontId, Rect, Sense, Stroke, Ui, Vec2};
use serde_json::Value;
use std::time::Instant;

use crate::theme::Theme;

/// Per-window UI state that outlives a frame.
#[derive(Default)]
pub struct RowActionState {
    pub menu: Option<MenuState>,
    pub expanded: std::collections::HashSet<String>,
    pub toast: Option<Toast>,
    pub icons: crate::icons::IconCache,
    pub behavior_menu: Option<String>,
    /// visible time range on the timeline, unix ms
    pub timeline_range: Option<(f64, f64)>,
    pub limit_pop: Option<LimitPopover>,
    pub freeze_pop: Option<FreezePopover>,
    /// apps being closed right now, so the window never blocks
    pub closing: std::collections::HashMap<String, Closing>,
    /// app hovered in a row or over a bar segment, they highlight each other
    pub hovered_app: Option<String>,
    /// row to scroll into view on the next frame
    pub scroll_to: Option<String>,
    /// animated bar segment widths by app name
    pub bar_widths: std::collections::HashMap<String, crate::motion::Anim>,
    /// first frame of the bar, for the wipe-in reveal
    pub bar_start: Option<Instant>,
    /// when the timeline page was first drawn, for its reveal
    pub timeline_start: Option<Instant>,
    /// count-up animators for big numbers
    pub total_anim: std::collections::HashMap<String, crate::motion::Anim>,
    /// last frame's row rectangles, for the hover diff log
    pub hover_rects: std::collections::HashMap<String, egui::Rect>,
    /// lowest memory per app in the last two minutes
    pub lowest: std::collections::HashMap<String, u64>,
    /// identity of the current list, to replay the entrance when it changes
    pub list_key: String,
    pub list_start: Option<Instant>,
    /// previous and current state text per app, for the crossfade
    pub state_texts: std::collections::HashMap<String, (String, String, Instant)>,
    /// drawn and target y per row, for the reflow between groups
    pub row_positions: std::collections::HashMap<String, (f32, f32, Instant)>,
}

impl RowActionState {
    pub fn say(&mut self, message: impl Into<String>) {
        self.toast = Some(Toast {
            message: message.into(),
            at: Instant::now(),
            undo: false,
        });
    }

    /// A toast for an action the undo journal can reverse.
    pub fn say_undoable(&mut self, message: impl Into<String>) {
        self.toast = Some(Toast {
            message: message.into(),
            at: Instant::now(),
            undo: true,
        });
    }

    pub fn live_toast(&self) -> Option<&Toast> {
        self.toast
            .as_ref()
            .filter(|t| t.at.elapsed().as_secs() < 10)
    }
}

pub struct Toast {
    pub message: String,
    pub at: Instant,
    pub undo: bool,
}

pub struct Closing {
    pub started: Instant,
    pub result: std::sync::Arc<std::sync::Mutex<Option<Result<(), String>>>>,
}

/// Phase and progress (0..1) of a close in flight.
pub fn closing_phase(state: &RowActionState, name: &str) -> Option<(&'static str, f32)> {
    let c = state.closing.get(name)?;
    let elapsed = c.started.elapsed().as_secs_f32();
    let done = c.result.lock().map(|r| r.is_some()).unwrap_or(false);
    let phase = if done {
        "Closed"
    } else if elapsed < 0.3 {
        "Waking it"
    } else if elapsed < 3.4 {
        "Asking it to close"
    } else {
        "Waiting up to 3 s"
    };
    Some((phase, (elapsed / 5.0).clamp(0.0, 1.0)))
}

#[derive(Clone)]
pub struct MenuState {
    pub group_id: String,
    pub anchor: Rect,
    pub protected: bool,
    pub priority_open: bool,
}

#[derive(Clone)]
pub struct LimitPopover {
    pub group_id: String,
    pub name: String,
    pub anchor: Rect,
    pub current_kb: u64,
    pub lowest_kb: u64,
    pub total_kb: u64,
    pub slider_kb: u64,
    pub selected: usize,
}

#[derive(Clone)]
pub struct FreezePopover {
    pub group_id: String,
    pub name: String,
    pub anchor: Rect,
    pub pids: Vec<u32>,
    pub pressure: f64,
}

/// Terminals get the child program list in the Close tooltip.
fn is_terminal(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        "kitty",
        "foot",
        "alacritty",
        "wezterm",
        "konsole",
        "ghostty",
        "xterm",
        "terminal",
        "term",
    ]
    .iter()
    .any(|t| lower.contains(t))
}

pub(crate) fn pids_of(group: &Value) -> Vec<u32> {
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

/// Live memory numbers for a popover, from the daemon once at open time.
pub(crate) fn memory_now() -> (u64, f64) {
    let sample = trim_client::fetch("sample").unwrap_or(Value::Null);
    let total = sample["mem"]["total_kb"].as_u64().unwrap_or(0);
    let pressure = sample["pressure"]["some_avg10"].as_f64().unwrap_or(0.0);
    (total, pressure)
}

fn log_click(label: &str, request: &str, group_id: &str, reply: &str, ms: u128) {
    eprintln!("click {label}");
    eprintln!("request {request} {group_id}");
    eprintln!("reply {reply} ({ms}ms)");
}

/// Draw the buttons for a row. The rectangle is reserved in every row, so
/// nothing moves when the buttons appear.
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
    let current_kb = group["pss_kb"].as_u64().unwrap_or(0);
    let pids = pids_of(group);
    let is_sys = trim_core::protected::is_protected(name);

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
    if state.closing.contains_key(&group_id) {
        // a close is in flight; no second one
        actions.push(("More", Act::More));
    } else if focused || protected || is_sys {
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
        let mut response = ui
            .allocate_rect(btn_rect, Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        // press feedback: the button shrinks slightly while held
        let press = if response.is_pointer_button_down_on() {
            0.96
        } else {
            1.0
        };
        let btn_rect = Rect::from_center_size(btn_rect.center(), btn_rect.size() * press);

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
        if label == "Close" {
            let mut tip = format!(
                "Closes {name}. It is killed after 3 seconds if it does not close. Unsaved work is lost."
            );
            if is_terminal(name) {
                let children: Vec<String> = group["members"]
                    .as_array()
                    .map(|m| {
                        m.iter()
                            .filter_map(|x| x["name"].as_str())
                            .filter(|n| !n.eq_ignore_ascii_case(name))
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                if !children.is_empty() {
                    tip.push_str(&format!(
                        "\nChild programs that end with it: {}",
                        children.join(", ")
                    ));
                }
            }
            response = response.on_hover_text(tip);
        }
        if response.clicked() {
            match act {
                Act::More => {
                    state.menu = Some(MenuState {
                        group_id: group_id.clone(),
                        anchor: btn_rect,
                        protected,
                        priority_open: false,
                    });
                }
                Act::Limit => {
                    let (total_kb, _) = memory_now();
                    let ceiling = (current_kb * 3 / 2).max(256 * 1024);
                    let floor = (current_kb / 4).max(256 * 1024);
                    let start = current_kb.clamp(floor, ceiling);
                    state.limit_pop = Some(LimitPopover {
                        group_id: group_id.clone(),
                        name: name.to_string(),
                        anchor: btn_rect,
                        current_kb,
                        lowest_kb: state.lowest.get(name).copied().unwrap_or(current_kb),
                        total_kb,
                        slider_kb: start,
                        selected: 0,
                    });
                }
                Act::Freeze => {
                    let (_, pressure) = memory_now();
                    state.freeze_pop = Some(FreezePopover {
                        group_id: group_id.clone(),
                        name: name.to_string(),
                        anchor: btn_rect,
                        pids: pids.clone(),
                        pressure,
                    });
                }
                Act::Wake => {
                    let started = Instant::now();
                    let reply = match trim_control::resume(&group_id) {
                        Ok(()) => {
                            state.say(format!("Woke {name}."));
                            "ok".to_string()
                        }
                        Err(e) => {
                            state.say(format!("{name} would not wake: {e}"));
                            format!("error {e}")
                        }
                    };
                    log_click(
                        label,
                        "wake",
                        &group_id,
                        &reply,
                        started.elapsed().as_millis(),
                    );
                }
                Act::Close => {
                    let started = Instant::now();
                    let root = pids.first().copied().unwrap_or(0);
                    let reply = match trim_control::quit(&group_id, root, &pids) {
                        Ok(()) => {
                            state.say(format!("Closed {name}."));
                            "ok".to_string()
                        }
                        Err(e) => {
                            state.say(format!("{name} would not close: {e}"));
                            format!("error {e}")
                        }
                    };
                    log_click(
                        label,
                        "close",
                        &group_id,
                        &reply,
                        started.elapsed().as_millis(),
                    );
                }
                Act::Uncap => {
                    let started = Instant::now();
                    let reply = match trim_control::remove_limit(&group_id) {
                        Ok(()) => {
                            state.say(format!("Removed the cap on {name}."));
                            "ok".to_string()
                        }
                        Err(e) => {
                            state.say(format!("{name} cap could not be removed: {e}"));
                            format!("error {e}")
                        }
                    };
                    log_click(
                        label,
                        "unwrap",
                        &group_id,
                        &reply,
                        started.elapsed().as_millis(),
                    );
                }
            }
            ui.ctx().request_repaint();
        }
        x += btn_width + gap;
    }

    if menu_open {
        draw_more_menu(ui, state, theme);
    }
    if state.limit_pop.is_some() {
        draw_limit_popover(ui, state, theme);
    }
    if state.freeze_pop.is_some() {
        draw_freeze_popover(ui, state, theme);
    }

    if state.expanded.contains(&group_id) {
        draw_processes(ui, &group_id, theme);
    }
}

fn draw_limit_popover(ui: &mut Ui, state: &mut RowActionState, theme: &Theme) {
    let Some(mut pop) = state.limit_pop.take() else {
        return;
    };
    let mut apply = false;
    let mut cancel = false;

    // keep the card on screen: it opens above the row when there is no room below
    let screen = ui.ctx().content_rect();
    let card_h = 330.0;
    let below = pop.anchor.max.y + 6.0;
    let top = if below + card_h > screen.max.y {
        (pop.anchor.min.y - card_h - 6.0).max(screen.min.y)
    } else {
        below
    };
    let left = (pop.anchor.min.x - 40.0)
        .min(screen.max.x - 344.0)
        .max(screen.min.x + 4.0);

    egui::Area::new(ui.make_persistent_id(("limit-pop", pop.group_id.clone())))
        .fixed_pos(egui::pos2(left, top))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::default()
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(10))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(77),
                })
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(316.0);
                    ui.label(
                        egui::RichText::new(format!("Limit {}", pop.name))
                            .size(15.0)
                            .strong()
                            .color(theme.text),
                    );
                    ui.add_space(4.0);
                    let body = if pop.lowest_kb < pop.current_kb {
                        format!(
                            "{} uses {} now. Lowest in the last 2 minutes: {}.",
                            pop.name,
                            crate::pages::mib(pop.current_kb),
                            crate::pages::mib(pop.lowest_kb)
                        )
                    } else {
                        format!(
                            "{} uses {} now.",
                            pop.name,
                            crate::pages::mib(pop.current_kb)
                        )
                    };
                    ui.label(egui::RichText::new(body).size(13.0).color(theme.muted));
                    ui.add_space(10.0);

                    let floor = (pop.current_kb / 4).max(256 * 1024);
                    let ceiling = (pop.current_kb * 3 / 2).max(floor + 1);
                    let options = [
                        (
                            format!("Hold at {}", crate::pages::mib(pop.current_kb)),
                            pop.current_kb.clamp(floor, ceiling),
                        ),
                        (
                            format!("Trim 20%: {}", crate::pages::mib(pop.current_kb * 8 / 10)),
                            (pop.current_kb * 8 / 10).clamp(floor, ceiling),
                        ),
                        (
                            format!("Trim 40%: {}", crate::pages::mib(pop.current_kb * 6 / 10)),
                            (pop.current_kb * 6 / 10).clamp(floor, ceiling),
                        ),
                        ("Custom".to_string(), pop.slider_kb),
                    ];
                    for (index, (label, value)) in options.iter().enumerate() {
                        let (row, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 28.0),
                            egui::Sense::click(),
                        );
                        let selected = pop.selected == index;
                        let bg = if selected {
                            theme.hover
                        } else if response.hovered() {
                            theme.hover.gamma_multiply(0.6)
                        } else {
                            egui::Color32::TRANSPARENT
                        };
                        ui.painter().rect_filled(row, 6.0, bg);
                        ui.painter().text(
                            egui::pos2(row.min.x + 10.0, row.center().y + 1.0),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(13.0),
                            theme.text,
                        );
                        if response.clicked() && index != 3 {
                            pop.selected = index;
                            pop.slider_kb = *value;
                        } else if response.clicked() {
                            pop.selected = 3;
                        }
                    }

                    ui.add_space(8.0);
                    let mut slider = pop.slider_kb;
                    if ui
                        .add(
                            egui::Slider::new(&mut slider, floor..=ceiling)
                                .custom_formatter(|v, _| crate::pages::mib(v as u64)),
                        )
                        .changed()
                    {
                        pop.slider_kb = slider;
                        pop.selected = 3;
                    }

                    ui.add_space(4.0);
                    let effect = if pop.slider_kb >= pop.current_kb {
                        format!(
                            "Stops {} from growing past {}. Nothing is moved now.",
                            pop.name,
                            crate::pages::mib(pop.slider_kb)
                        )
                    } else {
                        format!(
                            "Trim will move about {} of {}'s idle memory to compressed swap.",
                            crate::pages::mib(pop.current_kb - pop.slider_kb),
                            pop.name
                        )
                    };
                    ui.label(egui::RichText::new(effect).size(13.0).color(theme.muted));

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("How long")
                                .size(13.0)
                                .color(theme.muted),
                        );
                        ui.label(
                            egui::RichText::new(format!("Until {} quits", pop.name))
                                .size(13.0)
                                .color(theme.text),
                        );
                    });
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let primary = egui::Button::new(
                            egui::RichText::new(format!("Limit {}", pop.name))
                                .size(13.0)
                                .color(theme.ground),
                        )
                        .fill(theme.text)
                        .stroke(Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(6));
                        if ui.add(primary).clicked() {
                            apply = true;
                        }
                        let secondary = egui::Button::new(
                            egui::RichText::new("Cancel").size(13.0).color(theme.text),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, theme.line))
                        .corner_radius(egui::CornerRadius::same(6));
                        if ui.add(secondary).clicked() {
                            cancel = true;
                        }
                    });
                });
        });

    if apply {
        let size = pop.slider_kb.max(64 * 1024);
        let started = Instant::now();
        let pids = current_pids(&pop.group_id);
        let reply = match trim_control::limit(&pop.group_id, &pids, size * 1024) {
            Ok(bytes) => {
                state.say_undoable(format!(
                    "Limited {} to {}.",
                    pop.name,
                    crate::pages::mib(bytes / 1024)
                ));
                "ok".to_string()
            }
            Err(e) => {
                state.say(format!("{} could not be capped: {e}", pop.name));
                format!("error {e}")
            }
        };
        log_click(
            "Limit",
            "limit",
            &pop.group_id,
            &reply,
            started.elapsed().as_millis(),
        );
        return;
    }
    if !cancel {
        state.limit_pop = Some(pop);
    }
}

fn draw_freeze_popover(ui: &mut Ui, state: &mut RowActionState, theme: &Theme) {
    let Some(pop) = state.freeze_pop.take() else {
        return;
    };
    let mut choice: Option<bool> = None; // true = also reclaim
    let mut cancel = false;
    let reclaim_available = true;
    let recommend_reclaim = pop.pressure >= 5.0;

    egui::Area::new(ui.make_persistent_id(("freeze-pop", pop.group_id.clone())))
        .fixed_pos(egui::pos2(
            pop.anchor.min.x.min(ui.ctx().content_rect().max.x - 330.0),
            pop.anchor.max.y + 4.0,
        ))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::default()
                .fill(theme.raised)
                .stroke(Stroke::new(1.0, theme.line))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_min_width(300.0);
                    ui.set_max_width(320.0);
                    ui.label(
                        egui::RichText::new(format!("Freeze {}", pop.name))
                            .size(14.0)
                            .color(theme.text),
                    );
                    ui.label(
                        egui::RichText::new(format!("Memory pressure is {:.1}%.", pop.pressure))
                            .size(13.0)
                            .color(theme.muted),
                    );
                    ui.add_space(8.0);
                    if reclaim_available {
                        let label = if recommend_reclaim {
                            "Freeze and free memory (recommended)"
                        } else {
                            "Freeze and free memory"
                        };
                        let primary = egui::Button::new(
                            egui::RichText::new(label).size(13.0).color(theme.ground),
                        )
                        .fill(theme.text)
                        .stroke(Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(6));
                        if ui
                            .add_sized([ui.available_width(), 28.0], primary)
                            .clicked()
                        {
                            choice = Some(true);
                        }
                    }
                    let label = if recommend_reclaim {
                        "Freeze only"
                    } else {
                        "Freeze only (recommended)"
                    };
                    let secondary =
                        egui::Button::new(egui::RichText::new(label).size(13.0).color(theme.text))
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0, theme.line))
                            .corner_radius(egui::CornerRadius::same(6));
                    if ui
                        .add_sized([ui.available_width(), 28.0], secondary)
                        .clicked()
                    {
                        choice = Some(false);
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Stays frozen until you press Wake.")
                            .size(13.0)
                            .color(theme.muted),
                    );
                    let cancel_btn = egui::Button::new(
                        egui::RichText::new("Cancel").size(13.0).color(theme.text),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, theme.line))
                    .corner_radius(egui::CornerRadius::same(6));
                    if ui
                        .add_sized([ui.available_width(), 28.0], cancel_btn)
                        .clicked()
                    {
                        cancel = true;
                    }
                });
        });

    if let Some(reclaim) = choice {
        let started = Instant::now();
        let before: u64 = available_kb();
        let reply = match trim_control::freeze(&pop.group_id, &pop.pids) {
            Ok(()) => {
                if reclaim {
                    let target = pop.pids.len() as u64 * 64 * 1024 * 1024;
                    let _ = trim_core::actions::freeze_reclaim(
                        &pop.group_id,
                        &pop.name,
                        &pop.pids,
                        target,
                    );
                }
                let after: u64 = available_kb();
                let freed = after.saturating_sub(before);
                state.say_undoable(format!(
                    "Froze {}.{}",
                    pop.name,
                    if reclaim {
                        format!(" Freed {}.", crate::pages::mib(freed))
                    } else {
                        String::new()
                    }
                ));
                "ok".to_string()
            }
            Err(e) => {
                state.say(format!("{} would not freeze: {e}", pop.name));
                format!("error {e}")
            }
        };
        log_click(
            "Freeze",
            "freeze",
            &pop.group_id,
            &reply,
            started.elapsed().as_millis(),
        );
        return;
    }
    if !cancel {
        state.freeze_pop = Some(pop);
    }
}

fn available_kb() -> u64 {
    let sample = trim_client::fetch("sample").unwrap_or(Value::Null);
    sample["mem"]["available_kb"].as_u64().unwrap_or(0)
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
                    if item(ui, "Lower CPU priority", theme).clicked() {
                        if let Some(menu) = state.menu.as_mut() {
                            menu.priority_open = !menu.priority_open;
                        }
                    }
                    if state.menu.as_ref().map(|m| m.priority_open).unwrap_or(false) {
                        ui.horizontal(|ui| {
                            for (label, weight) in
                                [("Low", 25u64), ("Normal", 100), ("High", 400)]
                            {
                                let button = egui::Button::new(
                                    egui::RichText::new(label).size(13.0).color(theme.text),
                                )
                                .fill(theme.ground)
                                .stroke(Stroke::new(1.0, theme.line))
                                .corner_radius(egui::CornerRadius::same(6));
                                if ui.add(button).clicked() {
                                    let pids = current_pids(&gid);
                                    let app = find_group(&gid)
                                        .and_then(|g| g["name"].as_str().map(str::to_string))
                                        .unwrap_or_else(|| gid.clone());
                                    let started = Instant::now();
                                    let reply = match trim_core::actions::set_cpu_priority(
                                        &gid,
                                        &app,
                                        &pids,
                                        weight,
                                    ) {
                                        Ok(w) => {
                                            state.say(format!(
                                                "CPU priority for {app}: {label} (weight {w}). Applies to {} processes.",
                                                pids.len()
                                            ));
                                            "ok".to_string()
                                        }
                                        Err(e) => {
                                            state.say(format!("CPU priority failed: {e}"));
                                            format!("error {e}")
                                        }
                                    };
                                    log_click(
                                        "Lower CPU priority",
                                        "cpu.weight",
                                        &gid,
                                        &reply,
                                        started.elapsed().as_millis(),
                                    );
                                    close = true;
                                }
                            }
                        });
                    }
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
                        let started = Instant::now();
                        let reply = match trim_control::quit(&gid, root, &pids) {
                            Ok(()) => {
                                state.say("Force quit done.");
                                "ok".to_string()
                            }
                            Err(e) => {
                                state.say(format!("Force quit failed: {e}"));
                                format!("error {e}")
                            }
                        };
                        log_click(
                            "Force quit now",
                            "close",
                            &gid,
                            &reply,
                            started.elapsed().as_millis(),
                        );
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
