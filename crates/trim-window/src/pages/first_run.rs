// First run: a short "Reading your system" screen with real values.
// Shown once, until the owner continues; it changes nothing on its own.

use egui::{RichText, Ui};
use serde_json::Value;

use super::mib;
use crate::theme::Theme;

pub fn marker_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    std::path::PathBuf::from(home).join(".config/trim/first-run-done")
}

pub fn is_first_run() -> bool {
    !marker_path().exists()
}

/// Returns true when the owner pressed Continue.
pub fn first_run(ui: &mut Ui, sample: Option<&Value>, theme: &Theme) -> bool {
    let mut done = false;
    ui.vertical_centered(|ui| {
        ui.add_space(40.0);
        ui.label(
            RichText::new("Reading your system")
                .size(24.0)
                .color(theme.text),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("Trim only reads. It changes nothing until you say so.")
                .size(14.0)
                .color(theme.muted),
        );
        ui.add_space(20.0);
    });

    egui::Frame::default()
        .fill(theme.raised)
        .stroke(egui::Stroke::new(1.0, theme.line))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width().min(560.0));
            match sample {
                Some(s) => {
                    let total = s["mem"]["total_kb"].as_u64().unwrap_or(0);
                    let avail = s["mem"]["available_kb"].as_u64().unwrap_or(0);
                    let swap = s["mem"]["swap_total_kb"].as_u64().unwrap_or(0);
                    let apps = s["app_groups"].as_array().map(|a| a.len()).unwrap_or(0);
                    let temp = s["cpu"]["temp_c"].as_f64();
                    let threads = std::thread::available_parallelism()
                        .map(|n| n.get())
                        .unwrap_or(0);
                    let compositor = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")
                        .map(|_| "Hyprland")
                        .unwrap_or("not detected");
                    step(
                        ui,
                        "Memory and swap",
                        &format!(
                            "{} total, {} free, {} swap",
                            mib(total),
                            mib(avail),
                            mib(swap)
                        ),
                        theme,
                    );
                    step(ui, "Processor", &format!("{threads} threads"), theme);
                    step(
                        ui,
                        "Temperature sensor",
                        &match temp {
                            Some(t) => format!("{t:.0} °C"),
                            None => "none found".to_string(),
                        },
                        theme,
                    );
                    step(
                        ui,
                        "Apps grouped from processes",
                        &format!("{apps} apps"),
                        theme,
                    );
                    step(ui, "Window manager", compositor, theme);
                    step(
                        ui,
                        "Daemon",
                        if s["ts_ms"].as_u64().is_some() {
                            "answering"
                        } else {
                            "not answering"
                        },
                        theme,
                    );
                }
                None => {
                    step(ui, "Reading", "waiting for trimd to answer", theme);
                }
            }
        });

    ui.add_space(16.0);
    ui.vertical_centered(|ui| {
        let button = egui::Button::new(RichText::new("Continue").size(13.0).color(theme.ground))
            .fill(theme.text)
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(6));
        if ui.add_sized([120.0, 32.0], button).clicked() {
            if let Some(parent) = marker_path().parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(marker_path(), "1\n");
            done = true;
        }
    });
    done
}

fn step(ui: &mut Ui, title: &str, value: &str, theme: &Theme) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(14.0).strong().color(theme.text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value).size(13.0).color(theme.muted));
        });
    });
    ui.add_space(6.0);
}
