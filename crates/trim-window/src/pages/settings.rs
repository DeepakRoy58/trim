// Settings dialog.

use crate::settings::Settings;
use crate::theme::Theme;
use egui::{RichText, Ui};

pub fn settings_dialog(ui: &mut Ui, open: &mut bool, theme: &Theme, settings: &mut Settings) {
    if !*open {
        return;
    }
    egui::Window::new("Settings")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ui.ctx(), |ui| {
            ui.set_min_width(420.0);
            ui.add_space(8.0);
            ui.label(
                RichText::new("When memory gets tight")
                    .size(15.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(4.0);
            let mut mode = "Act automatically".to_string();
            egui::ComboBox::from_id_salt("ask_mode")
                .selected_text(&mode)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut mode, "Ask me".to_string(), "Ask me");
                    ui.selectable_value(
                        &mut mode,
                        "Act automatically".to_string(),
                        "Act automatically",
                    );
                    ui.selectable_value(&mut mode, "Only tell me".to_string(), "Only tell me");
                });
            ui.add_space(16.0);

            ui.label(
                RichText::new("Notifications")
                    .size(15.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(4.0);
            let mut notify = true;
            ui.checkbox(&mut notify, "Enable notifications");
            ui.add_space(16.0);

            ui.label(
                RichText::new("Text size")
                    .size(15.0)
                    .strong()
                    .color(theme.text),
            );
            ui.add_space(4.0);
            let mut text_size = settings.text_scale;
            if ui
                .add(
                    egui::Slider::new(&mut text_size, 80..=150)
                        .step_by(10.0)
                        .suffix("%"),
                )
                .changed()
            {
                settings.text_scale = text_size;
                settings.save();
            }
            ui.label(
                RichText::new("Ctrl plus, Ctrl minus, Ctrl 0")
                    .size(13.0)
                    .color(theme.muted),
            );
            ui.add_space(16.0);

            ui.separator();
            ui.add_space(8.0);
        });
}
