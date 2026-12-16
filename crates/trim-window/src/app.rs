// App state and the window shell: sidebar, header bar, content area.

use eframe::egui::{self, ColorImage, RichText, Stroke, TextureHandle};
use std::time::{Duration, Instant};
use trim_client::fetch;

use crate::pages;
use crate::settings::Settings;
use crate::theme::{self, Theme};
use crate::trace_replay::ReplayController;
use crate::ui::RowActionState;

pub const PAGES: [&str; 5] = ["Overview", "Apps", "Timeline", "Crash reports", "Health"];

pub struct App {
    pub page: usize,
    pub sample: Option<serde_json::Value>,
    pub history: Vec<serde_json::Value>,
    pub journal: Vec<trim_core::journal::Entry>,
    pub rules: Result<Vec<trim_policy::rules::Rule>, String>,
    pub checks: Vec<trim_core::doctor::Check>,
    pub replay: ReplayController,
    pub last_sample: Instant,
    pub last_history: Instant,
    pub last_journal: Instant,
    pub logo_texture: Option<TextureHandle>,
    pub row_state: RowActionState,
    pub filter: String,
    pub command: pages::CommandState,
    pub settings: Settings,
    /// compact samples seen while the window is open, for the timeline layers
    pub live_history: Vec<pages::timeline::Point>,
    /// unseen crash reports for the sidebar badge
    pub crash_unseen: usize,
    pub first_run: bool,
    /// sliding highlight in the sidebar nav
    pub nav_pill: crate::motion::Anim,
    /// open questions from the daemon
    pub questions: Vec<serde_json::Value>,
    pub owner: trim_core::settings::OwnerSettings,
    pub last_questions: Instant,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let now = Instant::now();
        let logo_texture = Self::load_logo(&cc.egui_ctx);
        Self {
            // dev hook: start on a page for screenshots, never shipped behavior change
            page: std::env::var("TRIM_START_PAGE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            sample: None,
            history: Vec::new(),
            journal: Vec::new(),
            rules: Ok(Vec::new()),
            checks: Vec::new(),
            replay: ReplayController::new(),
            last_sample: now - Duration::from_secs(5),
            last_history: now - Duration::from_secs(5),
            last_journal: now - Duration::from_secs(5),
            logo_texture,
            row_state: RowActionState::default(),
            filter: String::new(),
            command: pages::CommandState {
                open: std::env::var("TRIM_OPEN_COMMAND").is_ok(),
                ..Default::default()
            },
            settings: Settings::load(),
            live_history: Vec::new(),
            crash_unseen: 0,
            first_run: pages::first_run::is_first_run(),
            nav_pill: crate::motion::Anim::new(0.0),
            questions: Vec::new(),
            owner: trim_core::settings::OwnerSettings::load(),
            last_questions: Instant::now() - Duration::from_secs(5),
        }
    }

    fn load_logo(ctx: &egui::Context) -> Option<TextureHandle> {
        // embedded so installed and AppImage builds still find it
        let bytes = include_bytes!("../../../assets/icons/icon.png");
        let image = image::load_from_memory(bytes).ok()?;
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();
        let color_image =
            ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba.as_raw());
        Some(ctx.load_texture("trim-logo", color_image, egui::TextureOptions::default()))
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        if self.last_sample.elapsed() >= Duration::from_secs(1) {
            self.last_sample = Instant::now();
            self.sample = fetch("sample");
            if let Some(sample) = &self.sample {
                // store only what the timeline draws: names, sizes, totals.
                // keeping the full samples cost ~150 MiB.
                self.live_history
                    .push(pages::timeline::Point::from_sample(sample));
                // 15 minutes at one per second
                if self.live_history.len() > 900 {
                    self.live_history.remove(0);
                }
            }
        }
        if self.last_history.elapsed() >= Duration::from_secs(5) {
            self.last_history = Instant::now();
            if let Some(value) = fetch("history") {
                self.history = value["samples"].as_array().cloned().unwrap_or_default();
            }
        }
        // close results from the worker threads
        let finished: Vec<String> = self
            .row_state
            .closing
            .iter()
            .filter_map(|(name, c)| {
                let done = c.result.lock().map(|r| r.is_some()).unwrap_or(false);
                done.then(|| name.clone())
            })
            .collect();
        for name in finished {
            if let Some(c) = self.row_state.closing.remove(&name) {
                let res = c.result.lock().ok().and_then(|mut r| r.take());
                match res {
                    Some(Ok(())) => self.row_state.say(format!("Closed {name}.")),
                    Some(Err(e)) => self.row_state.say(format!("{name} would not close: {e}")),
                    None => {}
                }
            }
        }

        if self.last_questions.elapsed() >= Duration::from_secs(2) {
            self.last_questions = Instant::now();
            self.questions = fetch("questions")
                .and_then(|v| v["questions"].as_array().cloned())
                .unwrap_or_default();
        }
        // lowest memory per app in the last two minutes, for the limit popover
        if let Some(last) = self.live_history.last() {
            let cutoff = last.ts - 120_000.0;
            let mut lowest: std::collections::HashMap<String, u64> =
                std::collections::HashMap::new();
            for point in self.live_history.iter().filter(|p| p.ts >= cutoff) {
                for (name, kb) in &point.apps {
                    let entry = lowest.entry(name.clone()).or_insert(u64::MAX);
                    *entry = (*entry).min(*kb);
                }
            }
            self.row_state.lowest = lowest;
        }

        if self.last_journal.elapsed() >= Duration::from_secs(2) {
            self.last_journal = Instant::now();
            self.journal = trim_core::journal::last(50);
            let problems = trim_core::blackbox::last(600)
                .iter()
                .filter(|c| c.oom || c.temp_c > 90.0 || c.pressure_high)
                .count();
            // visiting the page marks them seen for this session
            self.crash_unseen = if self.page == 3 { 0 } else { problems };
            self.rules = trim_policy::rules::load().map_err(|e| e.to_string());
            self.checks = trim_core::doctor::checks();
        }
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    pub fn current_sample(&self) -> Option<serde_json::Value> {
        if let Some(sample) = self.replay.current_sample() {
            return Some(sample.clone());
        }
        self.sample.clone()
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, theme: &Theme, width: f32) {
        let frame = egui::Frame::default()
            .fill(theme.sidebar)
            .inner_margin(egui::Margin::same(16));
        egui::Panel::left("sidebar")
            .exact_size(width)
            .resizable(false)
            .frame(frame)
            .show(ui, |ui| {
                // icon and wordmark share one 24px band and one vertical center
                let (brand_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 24.0),
                    egui::Sense::hover(),
                );
                let mut brand_x = brand_rect.min.x;
                if let Some(logo) = &self.logo_texture {
                    let icon_rect = egui::Rect::from_min_size(
                        egui::pos2(brand_x, brand_rect.min.y),
                        egui::vec2(24.0, 24.0),
                    );
                    ui.painter().image(
                        logo.id(),
                        icon_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    brand_x += 24.0 + 8.0;
                }
                ui.painter().text(
                    egui::pos2(brand_x, brand_rect.center().y + 1.0),
                    egui::Align2::LEFT_CENTER,
                    "Trim",
                    egui::FontId::proportional(15.0),
                    theme.text,
                );
                ui.add_space(20.0);

                // sliding pill behind the selected nav item
                let nav_top = ui.cursor().min.y;
                let pitch = 36.0 + ui.spacing().item_spacing.y;
                let now = Instant::now();
                self.nav_pill.set_target(self.page.min(4) as f32, now);
                if self.nav_pill.is_animating(now) {
                    ui.ctx().request_repaint();
                }
                if self.page < PAGES.len() {
                    let pill_rect = egui::Rect::from_min_size(
                        egui::pos2(
                            ui.max_rect().min.x,
                            nav_top + self.nav_pill.value(now) * pitch,
                        ),
                        egui::vec2(ui.available_width(), 36.0),
                    );
                    ui.painter().rect_filled(pill_rect, 6.0, theme.hover);
                }

                for (index, name) in PAGES.iter().enumerate() {
                    let selected = self.page == index;
                    let badge = match index {
                        3 => self.crash_unseen,
                        4 => self.checks.iter().filter(|c| !c.ok).count(),
                        _ => 0,
                    };
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 36.0),
                        egui::Sense::click(),
                    );
                    let painter = ui.painter();
                    painter.rect_filled(
                        rect,
                        6.0,
                        if selected || response.hovered() {
                            theme.hover
                        } else {
                            theme.sidebar
                        },
                    );
                    painter.text(
                        egui::pos2(rect.min.x + 12.0, rect.center().y + 1.0),
                        egui::Align2::LEFT_CENTER,
                        *name,
                        egui::FontId::proportional(15.0),
                        theme.text,
                    );
                    if badge > 0 {
                        painter.text(
                            egui::pos2(rect.max.x - 12.0, rect.center().y + 1.0),
                            egui::Align2::RIGHT_CENTER,
                            badge.to_string(),
                            egui::FontId::proportional(13.0),
                            theme.muted,
                        );
                    }
                    if response.clicked() {
                        self.page = index;
                    }
                }

                ui.add_space(24.0);
                ui.separator();
                ui.add_space(8.0);

                let settings = egui::Button::new(RichText::new("Settings").size(13.0))
                    .stroke(Stroke::new(1.0, theme.line))
                    .fill(theme.sidebar);
                if ui
                    .add_sized([ui.available_width(), 36.0], settings)
                    .clicked()
                {
                    self.page = 5;
                }

                ui.with_layout(
                    egui::Layout::bottom_up(egui::Align::Center),
                    |ui| match &self.sample {
                        Some(sample) => {
                            // every Trim process, biggest first, for the tooltip
                            let mut parts: Vec<(String, u64)> = sample["app_groups"]
                                .as_array()
                                .map(|groups| {
                                    groups
                                        .iter()
                                        .filter(|g| {
                                            let name =
                                                g["name"].as_str().unwrap_or("").to_lowercase();
                                            name.starts_with("trim")
                                        })
                                        .map(|g| {
                                            (
                                                g["name"].as_str().unwrap_or("?").to_string(),
                                                g["pss_kb"].as_u64().unwrap_or(0),
                                            )
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            parts.sort_by_key(|(_, kb)| std::cmp::Reverse(*kb));
                            let trim_kb: u64 = parts.iter().map(|(_, kb)| kb).sum();
                            let detail = parts
                                .iter()
                                .map(|(name, kb)| format!("{name}: {}", theme::mib(*kb)))
                                .collect::<Vec<_>>()
                                .join("\n");
                            ui.label(
                                RichText::new(theme::mib(trim_kb))
                                    .strong()
                                    .size(15.0)
                                    .color(theme.text),
                            )
                            .on_hover_text(format!("Memory of every Trim process (PSS)\n{detail}"));
                            ui.label(RichText::new("Trim uses").size(13.0).color(theme.muted))
                                .on_hover_text("All Trim processes together, not just this window");
                        }
                        None => {
                            ui.label(
                                RichText::new("Trim not running")
                                    .size(13.0)
                                    .color(theme.warning),
                            );
                        }
                    },
                );
            });
    }

    fn header(&mut self, ui: &mut egui::Ui, theme: &Theme, padding: f32) {
        let frame = egui::Frame::default()
            .fill(theme.ground)
            .inner_margin(egui::Margin {
                left: padding as i8,
                right: padding as i8,
                top: 0,
                bottom: 0,
            })
            .stroke(Stroke::new(1.0, theme.line));
        egui::Panel::top("title")
            .exact_size(48.0)
            .resizable(false)
            .frame(frame)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    let title = if self.page < PAGES.len() {
                        PAGES[self.page]
                    } else {
                        "Settings"
                    };
                    ui.label(RichText::new(title).size(15.0).color(theme.text));
                });
            });
    }

    fn content(&mut self, ui: &mut egui::Ui, theme: &Theme, padding: f32) {
        let frame = egui::Frame::default()
            .fill(theme.ground)
            .inner_margin(egui::Margin {
                left: padding as i8,
                right: padding as i8,
                top: 24,
                bottom: 24,
            });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            if self.first_run {
                let sample = self.current_sample();
                if pages::first_run(ui, sample.as_ref(), theme) {
                    self.first_run = false;
                }
                return;
            }
            match self.page {
                0 => {
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| match self.current_sample() {
                            Some(sample) => {
                                pages::overview(ui, &sample, theme, &mut self.row_state)
                            }
                            None => {
                                ui.label(
                                    RichText::new("Waiting for trimd to answer.")
                                        .size(14.0)
                                        .color(theme.muted),
                                );
                            }
                        });
                }
                1 => {
                    let sample = self.current_sample().unwrap_or(serde_json::Value::Null);
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            pages::apps(ui, &sample, theme, &mut self.row_state, &mut self.filter);
                        });
                }
                2 => {
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            pages::timeline(
                                ui,
                                &self.live_history,
                                &self.history,
                                &self.journal,
                                theme,
                                &mut self.row_state,
                            );
                        });
                }
                3 => {
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            pages::crash_reports(ui, theme);
                        });
                }
                4 => {
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            pages::health(ui, &self.checks, theme);
                        });
                }
                _ => {
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            pages::settings_page(ui, theme, &mut self.settings, &mut self.owner);
                        });
                }
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), self.settings.scale());
        self.refresh(ui.ctx());
        let theme = Theme::from_ctx(ui.ctx());

        if ui
            .ctx()
            .input(|i| i.key_pressed(egui::Key::K) && i.modifiers.ctrl)
        {
            self.command.open = !self.command.open;
        }
        if ui.ctx().input(|i| i.modifiers.ctrl) {
            let (plus, minus, zero) = ui.ctx().input(|i| {
                (
                    i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals),
                    i.key_pressed(egui::Key::Minus),
                    i.key_pressed(egui::Key::Num0),
                )
            });
            if plus {
                self.settings.step_up();
            } else if minus {
                self.settings.step_down();
            } else if zero {
                self.settings.reset();
            }
        }

        let window_width = ui.ctx().content_rect().width();
        let sidebar_width = if window_width < 1100.0 {
            crate::columns::SIDEBAR_NARROW
        } else {
            crate::columns::SIDEBAR_WIDE
        };
        let padding = if window_width < 1100.0 {
            crate::columns::CONTENT_PADDING_NARROW
        } else {
            crate::columns::CONTENT_PADDING_WIDE
        };

        self.sidebar(ui, &theme, sidebar_width);
        self.header(ui, &theme, padding);
        self.content(ui, &theme, padding);

        if let Some(command) = pages::command_menu(ui, &mut self.command, &theme) {
            match command {
                pages::Command::GoTo(page) => self.page = page,
                pages::Command::Pause => {
                    let ok = trim_client::fetch("pause").is_some();
                    self.row_state.say(if ok {
                        "Trim paused for 1 hour."
                    } else {
                        "Could not pause Trim: daemon not answering."
                    });
                }
                pages::Command::Resume => {
                    let ok = trim_client::fetch("resume").is_some();
                    self.row_state.say(if ok {
                        "Trim resumed."
                    } else {
                        "Could not resume Trim: daemon not answering."
                    });
                }
                pages::Command::Settings => self.page = 5,
            }
        }

        let toast = self
            .row_state
            .live_toast()
            .map(|t| (t.message.clone(), t.undo, t.at.elapsed().as_secs_f32()));
        if let Some((msg, undo, age)) = toast {
            let mut undone = false;
            egui::Area::new(ui.make_persistent_id("toast"))
                .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-24.0, -24.0))
                .order(egui::Order::Foreground)
                .show(ui.ctx(), |ui| {
                    egui::Frame::default()
                        .fill(theme.raised)
                        .stroke(Stroke::new(1.0, theme.line))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.set_max_width(360.0);
                                ui.label(RichText::new(msg).size(13.0).color(theme.text));
                                if undo {
                                    let button = egui::Button::new(
                                        RichText::new("Undo").size(13.0).color(theme.text),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .stroke(Stroke::new(1.0, theme.line))
                                    .corner_radius(egui::CornerRadius::same(6));
                                    if ui.add(button).clicked() {
                                        undone = true;
                                    }
                                }
                            });
                            // remaining time
                            let left = (1.0 - age / 10.0).clamp(0.0, 1.0);
                            let (line, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 3.0),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(line, 1.0, theme.muted.gamma_multiply(0.4));
                            let filled = egui::Rect::from_min_size(
                                line.min,
                                egui::vec2(line.width() * left, line.height()),
                            );
                            ui.painter().rect_filled(filled, 1.0, theme.muted);
                        });
                });
            if undone {
                match trim_control::undo_last() {
                    Ok(Some(sentence)) => self.row_state.say(sentence),
                    Ok(None) => self.row_state.say("There was nothing to undo."),
                    Err(e) => self.row_state.say(format!("Cannot undo: {e}")),
                }
            }
        }
    }
}
