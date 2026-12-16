// Settings page: same design language as the rest of the window, only
// controls that actually change something.

use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::settings::Settings;
use crate::theme::Theme;

pub fn settings_page(
    ui: &mut Ui,
    theme: &Theme,
    settings: &mut Settings,
    owner: &mut trim_core::settings::OwnerSettings,
) {
    section(
        ui,
        "When memory gets tight",
        "Trim asks or acts when memory pressure stays above the threshold.",
        theme,
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (label, mode) in [
            ("Ask me", "ask"),
            ("Act automatically", "auto"),
            ("Only tell me", "tell"),
        ] {
            let selected = owner.ask_mode == mode;
            let button = egui::Button::new(RichText::new(label).size(13.0).color(if selected {
                theme.text
            } else {
                theme.muted
            }))
            .fill(if selected { theme.hover } else { theme.ground })
            .stroke(Stroke::new(1.0, theme.line))
            .corner_radius(egui::CornerRadius::same(6));
            if ui.add(button).clicked() && !selected {
                owner.ask_mode = mode.to_string();
                owner.save();
            }
        }
    });
    ui.add_space(8.0);
    let mut threshold = owner.threshold_pct;
    if ui
        .add_sized(
            [320.0, 24.0],
            egui::Slider::new(&mut threshold, 5..=90)
                .suffix("%")
                .text("Memory pressure threshold"),
        )
        .changed()
    {
        owner.threshold_pct = threshold;
        owner.save();
    }

    ui.add_space(24.0);
    section(
        ui,
        "Text size",
        "Changes only the font scale of the window, nothing else.",
        theme,
    );
    ui.add_space(6.0);
    let mut text_size = settings.text_scale;
    let slider = egui::Slider::new(&mut text_size, 80..=150)
        .step_by(10.0)
        .suffix("%")
        .trailing_fill(true);
    if ui.add_sized([320.0, 24.0], slider).changed() {
        settings.text_scale = text_size;
        settings.save();
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new("Ctrl plus, Ctrl minus, Ctrl 0")
            .size(13.0)
            .color(theme.muted),
    );
    ui.add_space(8.0);
    ui.label(
        RichText::new("The quick brown fox jumps over the lazy dog. 0123456789 GiB MiB % °C")
            .size((15.0 * settings.scale()).clamp(13.0, 22.0))
            .color(theme.text),
    );

    ui.add_space(24.0);
    section(
        ui,
        "Hooks",
        "Scripts in this folder run when Trim freezes, wakes or limits an app.",
        theme,
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let home = std::env::var("HOME").unwrap_or_default();
        ui.label(
            RichText::new(format!("{home}/.config/trim/hooks/"))
                .size(13.0)
                .monospace()
                .color(theme.muted),
        );
        let button = egui::Button::new(RichText::new("Open folder").size(13.0).color(theme.text))
            .fill(theme.ground)
            .stroke(Stroke::new(1.0, theme.line))
            .corner_radius(egui::CornerRadius::same(6));
        if ui.add(button).clicked() {
            let _ = std::process::Command::new("xdg-open")
                .arg(format!("{home}/.config/trim/hooks"))
                .status();
        }
    });

    ui.add_space(24.0);
    section(
        ui,
        "About",
        "Trim, a memory manager for Linux laptops.",
        theme,
    );
    ui.add_space(6.0);
    info_row(ui, "Version", env!("CARGO_PKG_VERSION"), theme);
    info_row(ui, "License", "Blue Oak 1.0.0", theme);
    info_row(ui, "Daemon socket", "/run/user/{uid}/trim.sock", theme);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        for (label, url) in [
            ("Source", "https://github.com/DeepakRoy58/trim"),
            ("Docs", "https://github.com/DeepakRoy58/trim/tree/main/docs"),
        ] {
            if ui
                .add(
                    egui::Button::new(RichText::new(label).size(13.0).color(theme.text))
                        .fill(theme.ground)
                        .stroke(Stroke::new(1.0, theme.line))
                        .corner_radius(egui::CornerRadius::same(6)),
                )
                .clicked()
            {
                let _ = std::process::Command::new("xdg-open").arg(url).status();
            }
        }
    });
}

fn section(ui: &mut Ui, title: &str, note: &str, theme: &Theme) {
    ui.label(RichText::new(title).size(16.0).strong().color(theme.text));
    ui.add_space(2.0);
    ui.label(RichText::new(note).size(13.0).color(theme.muted));
}

fn info_row(ui: &mut Ui, label: &str, value: &str, theme: &Theme) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(13.0).color(theme.muted));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .size(13.0)
                    .monospace()
                    .color(theme.text),
            );
        });
    });
}

/// Divider used between sections on the settings page.
#[allow(dead_code)]
fn rule(ui: &mut Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
    let y = rect.center().y.round() + 0.5;
    ui.painter().line_segment(
        [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
        Stroke::new(1.0, theme.line),
    );
    let _ = (Align2::LEFT_TOP, FontId::proportional(13.0), Rect::NOTHING);
}
