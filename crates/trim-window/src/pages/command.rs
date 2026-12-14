// Command menu: Ctrl K. A filter input and a short list of real commands.

use egui::{Key, Rect, Stroke, Ui, Vec2};

use crate::theme::Theme;

#[derive(Default)]
pub struct CommandState {
    pub open: bool,
    pub filter: String,
    pub selected: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Command {
    GoTo(usize),
    Pause,
    Resume,
    Settings,
}

impl Command {
    fn label(self) -> &'static str {
        match self {
            Command::GoTo(0) => "Go to Overview",
            Command::GoTo(1) => "Go to Apps",
            Command::GoTo(2) => "Go to Timeline",
            Command::GoTo(3) => "Go to Crash reports",
            Command::GoTo(_) => "Go to Health",
            Command::Pause => "Pause Trim for 1 hour",
            Command::Resume => "Resume Trim",
            Command::Settings => "Open Settings",
        }
    }
}

const COMMANDS: [Command; 8] = [
    Command::GoTo(0),
    Command::GoTo(1),
    Command::GoTo(2),
    Command::GoTo(3),
    Command::GoTo(4),
    Command::Pause,
    Command::Resume,
    Command::Settings,
];

/// Draws the menu when open and returns the chosen command.
pub fn command_menu(ui: &mut Ui, state: &mut CommandState, theme: &Theme) -> Option<Command> {
    if !state.open {
        return None;
    }

    let matches: Vec<Command> = COMMANDS
        .iter()
        .copied()
        .filter(|c| {
            let needle = state.filter.trim().to_lowercase();
            needle.is_empty() || c.label().to_lowercase().contains(&needle)
        })
        .collect();
    if state.selected >= matches.len() {
        state.selected = matches.len().saturating_sub(1);
    }

    // keyboard
    let mut chosen = None;
    ui.ctx().input(|i| {
        if i.key_pressed(Key::Escape) {
            state.open = false;
        }
        if i.key_pressed(Key::ArrowDown) && !matches.is_empty() {
            state.selected = (state.selected + 1) % matches.len();
        }
        if i.key_pressed(Key::ArrowUp) && !matches.is_empty() {
            state.selected = (state.selected + matches.len() - 1) % matches.len();
        }
        if i.key_pressed(Key::Enter) && !matches.is_empty() {
            chosen = Some(matches[state.selected]);
        }
    });
    if let Some(cmd) = chosen {
        state.open = false;
        state.filter.clear();
        return Some(cmd);
    }

    let screen = ui.ctx().content_rect();
    let width = 560.0_f32.min(screen.width() - 32.0);
    let height = 44.0 + 8.0 + matches.len() as f32 * 36.0 + 16.0;
    let card = Rect::from_center_size(screen.center(), Vec2::new(width, height));

    // dim and card behind everything, unclipped
    // the card background must sit BELOW the interactive rows, which live in
    // a Foreground Area
    let layer = egui::LayerId::new(egui::Order::Middle, ui.make_persistent_id("cmd-layer"));
    let painter = ui.ctx().layer_painter(layer);
    painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(120));
    painter.rect_filled(card, 10.0, theme.raised);
    painter.rect_stroke(
        card,
        10.0,
        Stroke::new(1.0, theme.line),
        egui::StrokeKind::Middle,
    );

    let mut chosen = None;
    egui::Area::new(ui.make_persistent_id("command-menu"))
        .fixed_pos(card.min + Vec2::new(8.0, 8.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.set_width(width - 16.0);
            let edit = egui::TextEdit::singleline(&mut state.filter)
                .hint_text("Type a command")
                .desired_width(width - 16.0);
            let response = ui.add_sized([width - 16.0, 44.0], edit);
            response.request_focus();

            ui.add_space(8.0);
            for (index, cmd) in matches.iter().enumerate() {
                let selected = index == state.selected;
                let text = egui::RichText::new(cmd.label())
                    .size(14.0)
                    .color(theme.text);
                let button = egui::Button::new(text)
                    .fill(if selected {
                        theme.hover
                    } else {
                        egui::Color32::TRANSPARENT
                    })
                    .stroke(Stroke::NONE)
                    .corner_radius(egui::CornerRadius::same(6));
                let response = ui.add_sized([width - 16.0, 36.0], button);
                if response.hovered() {
                    state.selected = index;
                }
                if response.clicked() {
                    chosen = Some(*cmd);
                }
            }
        });

    if let Some(cmd) = chosen {
        state.open = false;
        state.filter.clear();
        return Some(cmd);
    }

    // a click outside the card closes it
    if ui.ctx().input(|i| i.pointer.any_click()) {
        if let Some(pos) = ui.ctx().pointer_latest_pos() {
            if !card.contains(pos) {
                state.open = false;
                state.filter.clear();
            }
        }
    }
    None
}
