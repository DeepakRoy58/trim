// Row action buttons, drawn inside the reserved actions rectangle.

use egui::{Align2, FontId, Rect, Sense, Stroke, Ui};

use crate::theme::Theme;

type ActionItem<'a> = (&'a str, Box<dyn FnOnce()>);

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

    let mut actions: Vec<ActionItem> = Vec::new();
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
        let btn_rect = Rect::from_min_size(egui::pos2(x, y), egui::vec2(btn_width, btn_height));
        let response = ui.allocate_rect(btn_rect, Sense::click());

        let bg = if response.hovered() {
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
            on_click();
            ui.ctx().request_repaint();
        }
        x += btn_width + gap;
    }
}