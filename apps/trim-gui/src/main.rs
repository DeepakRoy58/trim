// trim: native window. shows what the daemon sees and what Trim did.
mod daemon;
mod pages;
mod theme;

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use eframe::egui::{RichText, Stroke, Margin, Image, ColorImage, TextureHandle};

const PAGES: [&str; 5] = ["Overview", "Apps", "Timeline", "Crash reports", "Health"];

struct App {
    page: usize,
    sample: Option<serde_json::Value>,
    history: Vec<serde_json::Value>,
    journal: Vec<trim_core::journal::Entry>,
    rules: Result<Vec<trim_policy::rules::Rule>, String>,
    checks: Vec<trim_core::doctor::Check>,
    message: Option<String>,
    settings_open: bool,
    last_sample: Instant,
    last_history: Instant,
    last_journal: Instant,
    logo_texture: Option<TextureHandle>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let now = Instant::now();
        
        // Load the logo image
        let logo_texture = Self::load_logo(&cc.egui_ctx);
        
        Self {
            page: 0,
            sample: None,
            history: Vec::new(),
            journal: Vec::new(),
            rules: Ok(Vec::new()),
            checks: Vec::new(),
            message: None,
            settings_open: false,
            last_sample: Instant::now() - Duration::from_secs(5),
            last_history: Instant::now() - Duration::from_secs(5),
            last_journal: Instant::now() - Duration::from_secs(5),
            logo_texture,
        }
    }
    
    fn load_logo(ctx: &egui::Context) -> Option<TextureHandle> {
        let icon_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("icons/icon.png");
        if let Ok(bytes) = std::fs::read(&icon_path) {
            if let Ok(image) = image::load_from_memory(&bytes) {
                let rgba = image.to_rgba8();
                let (width, height) = rgba.dimensions();
                let color_image = ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba.as_raw());
                Some(ctx.load_texture("trim-logo", color_image, egui::TextureOptions::default()))
            } else {
                None
            }
        } else {
            None
        }
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        if self.last_sample.elapsed() >= Duration::from_secs(1) {
            self.last_sample = Instant::now();
            self.sample = daemon::fetch("sample");
        }
        if self.last_history.elapsed() >= Duration::from_secs(5) {
            self.last_history = Instant::now();
            if let Some(value) = daemon::fetch("history") {
                self.history = value["samples"].as_array().cloned().unwrap_or_default();
            }
        }
        if self.last_journal.elapsed() >= Duration::from_secs(2) {
            self.last_journal = Instant::now();
            self.journal = trim_core::journal::last(50);
            self.rules = match trim_policy::rules::load() {
                Ok(rules) => Ok(rules),
                Err(e) => Err(e.to_string()),
            };
            self.checks = trim_core::doctor::checks();
        }
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx());
        self.refresh(ui.ctx());

        // Settings button in sidebar footer area
        let settings_button_clicked = {
            // We'll draw it in the sidebar
            false
        };

        // Sidebar: 240px, padding 16 left/right, 16 top
        let sidebar_frame = egui::Frame::default()
            .fill(theme::SIDEBAR)
            .inner_margin(Margin::same(16));
        egui::Panel::left("sidebar")
            .exact_size(240.0)
            .resizable(false)
            .frame(sidebar_frame)
            .show(ui, |ui| {
                // Centered icon + "trim" centered
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    if let Some(logo) = &self.logo_texture {
                        ui.add(Image::new(logo).fit_to_exact_size(egui::Vec2::new(48.0, 48.0)));
                        ui.add_space(8.0);
                    }
                    ui.label(RichText::new("trim").strong().size(15.0).color(theme::EMBER));
                });
                ui.add_space(20.0);
                
                // Search button: 36px high, full width, 1px border
                let search_btn = egui::Button::new(RichText::new("Search").size(14.0))
                    .stroke(Stroke::new(1.0, theme::LINE));
                if ui.add_sized([ui.available_width(), 36.0], search_btn).clicked() {
                    // TODO: open command menu
                }
                ui.add_space(12.0);
                
                // Navigation items: 36px high, 15px text
                for (index, name) in PAGES.iter().enumerate() {
                    let selected = self.page == index;
                    if ui.selectable_label(selected, RichText::new(*name).size(15.0).color(theme::TEXT)).clicked() {
                        self.page = index;
                    }
                }
                
                ui.add_space(24.0);
                ui.separator();
                ui.add_space(8.0);
                
                // Settings button
                if ui.add_sized([ui.available_width(), 36.0], egui::Button::new(RichText::new("Settings").size(14.0))).clicked() {
                    self.settings_open = true;
                }
                ui.add_space(8.0);
                
                // Footer pinned to bottom: "trim uses" in 13px muted above value in 15px
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    match &self.sample {
                        Some(sample) => {
                            let trim_kb: u64 = sample["app_groups"]
                                .as_array()
                                .map(|groups| {
                                    groups.iter()
                                        .filter(|g| {
                                            let name = g["name"].as_str().unwrap_or("").to_lowercase();
                                            name.contains("trim") || name.contains("trim-gui") || name.contains("trim-tui")
                                        })
                                        .map(|g| g["pss_kb"].as_u64().unwrap_or(0))
                                        .sum()
                                })
                                .unwrap_or(0);
                            ui.label(RichText::new(pages::mib(trim_kb)).strong().size(15.0).color(theme::TEXT));
                            ui.label(RichText::new("trim uses").size(13.0).color(theme::MUTED));
                        }
                        None => {
                            ui.label(RichText::new("trim not running").size(13.0).color(theme::WARN));
                        }
                    }
                });
            });

        // Header bar: 48px height, 1px bottom border, page title at content left edge
        let header_frame = egui::Frame::default()
            .fill(theme::PANEL)
            .inner_margin(Margin { left: 32, right: 32, top: 0, bottom: 0 })
            .stroke(Stroke::new(1.0, theme::LINE));
        egui::Panel::top("title")
            .exact_size(48.0)
            .resizable(false)
            .frame(header_frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(match self.page {
                            0 => "Overview",
                            1 => "Apps",
                            2 => "Timeline",
                            3 => "Crash reports",
                            _ => "Health",
                        })
                        .strong()
                        .size(15.0)
                        .color(theme::TEXT),
                    );
                });
            });

        // Content: padding 32 left/right, 24 top
        let content_frame = egui::Frame::default()
            .fill(theme::GROUND)
            .inner_margin(Margin { left: 32, right: 32, top: 24, bottom: 24 });
        egui::CentralPanel::default()
            .frame(content_frame)
            .show(ui, |ui| match self.page {
                0 => match &self.sample {
                    Some(sample) => pages::overview(ui, sample),
                    None => {
                        ui.label(RichText::new("Waiting for trimd to answer.").size(14.0).color(theme::MUTED));
                    }
                },
                1 => pages::apps_page(ui, self.sample.as_ref().unwrap_or(&serde_json::Value::Null)),
                2 => pages::timeline(ui, &self.history, &self.journal),
                3 => pages::crash_reports(ui),
                _ => pages::health(ui, &self.checks),
            });
        
        // Settings dialog (outside the closure to avoid move)
        if self.settings_open {
            pages::settings_dialog(ui, &mut self.settings_open);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Trim",
        options,
        Box::new(|cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(App::new(cc)))
        }),
    )
}