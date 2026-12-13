// The pages of the window. Every number comes from the kernel or the daemon.

pub mod apps;
pub mod overview;
pub mod settings;

pub use apps::apps;
pub use overview::overview;
pub use settings::settings_dialog;

use egui::{Align2, Color32, FontId, Rect, Ui};

/// Draw text into a cell rectangle, clipping with an ellipsis when too wide.
pub fn draw_text(
    ui: &mut Ui,
    text: &str,
    rect: Rect,
    align: Align2,
    font: FontId,
    color: Color32,
) {
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    let pos = match align {
        Align2::LEFT_CENTER => rect.left_center(),
        Align2::RIGHT_CENTER => rect.right_center(),
        Align2::CENTER_CENTER => rect.center(),
        Align2::LEFT_TOP => rect.left_top(),
        Align2::RIGHT_TOP => rect.right_top(),
        _ => rect.left_center(),
    };
    if galley.size().x <= rect.width() {
        painter.galley(pos, galley, color);
        return;
    }
    let mut truncated = text.to_string();
    while !truncated.is_empty() {
        let test = format!("{truncated}…");
        let test_galley = painter.layout_no_wrap(test, font.clone(), color);
        if test_galley.size().x <= rect.width() {
            let test_pos = match align {
                Align2::LEFT_CENTER => rect.left_center(),
                Align2::RIGHT_CENTER => rect.right_center(),
                Align2::CENTER_CENTER => rect.center(),
                Align2::LEFT_TOP => rect.left_top(),
                Align2::RIGHT_TOP => rect.right_top(),
                _ => rect.left_center(),
            };
            painter.galley(test_pos, test_galley, color);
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