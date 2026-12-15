// The pages of the window. Every number comes from the kernel or the daemon.

pub mod apps;
pub mod command;
pub mod first_run;
pub mod crash;
pub mod health;
pub mod overview;
pub mod settings;
pub mod timeline;

pub use apps::apps;
pub use command::{command_menu, Command, CommandState};
pub use first_run::first_run;
pub use crash::crash_reports;
pub use health::health;
pub use overview::overview;
pub use settings::settings_dialog;
pub use timeline::timeline;

use egui::{Align2, Color32, FontId, Rect, Ui};

/// Draw text into a cell rectangle, clipping with an ellipsis when too wide.
pub fn draw_text(ui: &mut Ui, text: &str, rect: Rect, align: Align2, font: FontId, color: Color32) {
    let painter = ui.painter();
    // painter.text applies the alignment to the galley; painter.galley would
    // anchor at the top-left corner and push right-aligned text out of its cell
    let pos = match align {
        Align2::LEFT_CENTER => rect.left_center(),
        Align2::RIGHT_CENTER => rect.right_center(),
        Align2::CENTER_CENTER => rect.center(),
        Align2::LEFT_TOP => rect.left_top(),
        Align2::RIGHT_TOP => rect.right_top(),
        _ => rect.left_center(),
    };
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    if galley.size().x <= rect.width() {
        painter.text(pos, align, text, font, color);
        return;
    }
    let mut truncated = text.to_string();
    while !truncated.is_empty() {
        let test = format!("{truncated}…");
        let test_galley = painter.layout_no_wrap(test.clone(), font.clone(), color);
        if test_galley.size().x <= rect.width() {
            painter.text(pos, align, &test, font, color);
            return;
        }
        truncated.pop();
    }
}

/// Human readable memory from KiB. Floor to 2 decimals from 1 GiB, whole MiB below.
pub fn mib(kb: u64) -> String {
    let m = kb as f64 / 1024.0;
    if m >= 1024.0 {
        format!("{:.2} GiB", (m / 1024.0 * 100.0).floor() / 100.0)
    } else {
        format!("{:.0} MiB", m.floor())
    }
}

/// A 1px separator line drawn on a pixel center.
pub fn hline(ui: &Ui, rect: Rect, color: Color32) {
    let y = (rect.center().y).round() + 0.5;
    ui.painter().line_segment(
        [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
        egui::Stroke::new(1.0, color),
    );
}

/// True for desktop shell, session services and other protected processes.
pub fn is_system_service(group: &serde_json::Value) -> bool {
    let name = group["name"].as_str().unwrap_or("").to_lowercase();
    trim_core::protected::is_protected(&name)
}

/// Short label for the monogram badge of apps without a desktop icon.
pub fn monogram(name: &str) -> String {
    let lower = name.to_lowercase();
    let known = [
        ("node", "JS"),
        ("python", "Py"),
        ("systemd", "sd"),
        ("pipewire", "PW"),
        ("wireplumber", "PW"),
        ("xdg-", "xdg"),
        ("dbus", "db"),
        ("kde", "K"),
        ("gnome", "G"),
        ("hypr", "H"),
        ("kitty", "k"),
        ("bash", "sh"),
        ("zsh", "sh"),
        ("fish", "sh"),
        ("trim", "T"),
    ];
    for (prefix, label) in known {
        if lower.starts_with(prefix) {
            return label.to_string();
        }
    }
    let mut chars = name.chars().filter(|c| c.is_alphanumeric());
    match (chars.next(), chars.next()) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_lowercase()),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_string(),
    }
}

/// App marker: the real desktop icon when one exists, otherwise a rounded
/// badge in the app color with a short monogram.
pub fn draw_app_marker(
    ui: &mut Ui,
    cell: Rect,
    name: &str,
    focused: bool,
    theme: &crate::theme::Theme,
    icons: &mut crate::icons::IconCache,
) {
    let size = 16.0;
    let marker = Rect::from_center_size(cell.center(), egui::vec2(size, size));
    if let Some(texture) = icons.texture(ui.ctx(), name) {
        ui.painter().image(
            texture.id(),
            marker,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }
    let color = if focused {
        theme.text
    } else {
        theme.app_color(name, 0)
    };
    ui.painter().rect_filled(marker, 4.0, color);
    let contrast =
        if 0.299 * color.r() as f32 + 0.587 * color.g() as f32 + 0.114 * color.b() as f32 > 140.0 {
            Color32::from_rgb(0x11, 0x11, 0x13)
        } else {
            Color32::from_rgb(0xf2, 0xf2, 0xf3)
        };
    let label = monogram(name);
    let font = if label.chars().count() > 1 {
        FontId::proportional(10.0)
    } else {
        FontId::proportional(12.0)
    };
    ui.painter().text(
        marker.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        contrast,
    );
}

#[cfg(test)]
mod tests {
    use super::monogram;

    #[test]
    fn monograms_are_short_and_recognizable() {
        assert_eq!(monogram("node"), "JS");
        assert_eq!(monogram("python3.14"), "Py");
        assert_eq!(monogram("systemd-journal"), "sd");
        assert_eq!(monogram("Zen Browser"), "Ze");
        assert_eq!(monogram("opencode"), "Op");
        assert_eq!(monogram(""), "?");
    }
}
