// Design tokens and theme application.
// Design tokens: dark and light palettes.

use egui::{Color32, Context, FontId, Stroke, TextStyle, Visuals};
use std::collections::BTreeMap;

/// Dark theme tokens
pub mod dark {
    use egui::Color32;
    pub const GROUND: Color32 = Color32::from_rgb(0x0f, 0x0f, 0x10);
    pub const SIDEBAR: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0c);
    pub const RAISED: Color32 = Color32::from_rgb(0x16, 0x16, 0x17);
    pub const HOVER: Color32 = Color32::from_rgb(0x1d, 0x1d, 0x1f);
    pub const LINE: Color32 = Color32::from_rgb(0x26, 0x26, 0x28);
    pub const TEXT: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf3);
    pub const MUTED: Color32 = Color32::from_rgb(0x9a, 0x9a, 0x9f);
    pub const SUCCESS: Color32 = Color32::from_rgb(0x5f, 0xbf, 0x7f);
    pub const WARNING: Color32 = Color32::from_rgb(0xe5, 0xa2, 0x4a);
    pub const DANGER: Color32 = Color32::from_rgb(0xe5, 0x64, 0x5a);
    pub const SYSTEM_SEGMENT: Color32 = Color32::from_rgb(0x4a, 0x4d, 0x53);
    pub const OTHER_APPS: Color32 = Color32::from_rgb(0x8f, 0x92, 0x99);
}

/// Light theme tokens
pub mod light {
    use egui::Color32;
    pub const GROUND: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    pub const SIDEBAR: Color32 = Color32::from_rgb(0xf6, 0xf6, 0xf7);
    pub const RAISED: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf3);
    pub const HOVER: Color32 = Color32::from_rgb(0xeb, 0xeb, 0xed);
    pub const LINE: Color32 = Color32::from_rgb(0xe3, 0xe3, 0xe6);
    pub const TEXT: Color32 = Color32::from_rgb(0x11, 0x11, 0x13);
    pub const MUTED: Color32 = Color32::from_rgb(0x5f, 0x5f, 0x66);
    pub const SUCCESS: Color32 = Color32::from_rgb(0x2f, 0x8f, 0x55);
    pub const WARNING: Color32 = Color32::from_rgb(0xb7, 0x79, 0x1f);
    pub const DANGER: Color32 = Color32::from_rgb(0xc9, 0x37, 0x2c);
    pub const SYSTEM_SEGMENT: Color32 = Color32::from_rgb(0xb4, 0xb7, 0xbe);
    pub const OTHER_APPS: Color32 = Color32::from_rgb(0x7b, 0x80, 0x87);
}

/// Current theme (follows system)
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn from_system(ctx: &Context) -> Self {
        match ctx.theme() {
            egui::Theme::Dark => ThemeMode::Dark,
            egui::Theme::Light => ThemeMode::Light,
        }
    }
}

/// Theme struct with current colors
#[derive(Clone, Copy)]
pub struct Theme {
    pub mode: ThemeMode,
    pub ground: Color32,
    pub sidebar: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub system_segment: Color32,
    pub other_apps: Color32,
}

impl Theme {
    pub fn new(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                mode,
                ground: dark::GROUND,
                sidebar: dark::SIDEBAR,
                raised: dark::RAISED,
                hover: dark::HOVER,
                line: dark::LINE,
                text: dark::TEXT,
                muted: dark::MUTED,
                success: dark::SUCCESS,
                warning: dark::WARNING,
                danger: dark::DANGER,
                system_segment: dark::SYSTEM_SEGMENT,
                other_apps: dark::OTHER_APPS,
            },
            ThemeMode::Light => Self {
                mode,
                ground: light::GROUND,
                sidebar: light::SIDEBAR,
                raised: light::RAISED,
                hover: light::HOVER,
                line: light::LINE,
                text: light::TEXT,
                muted: light::MUTED,
                success: light::SUCCESS,
                warning: light::WARNING,
                danger: light::DANGER,
                system_segment: light::SYSTEM_SEGMENT,
                other_apps: light::OTHER_APPS,
            },
        }
    }

    pub fn from_ctx(ctx: &Context) -> Self {
        Self::new(ThemeMode::from_system(ctx))
    }

    /// App color for a name. The assignment is stored in ui.toml so an app
    /// keeps its color across runs; index only breaks ties for new names.
    pub fn app_color(&self, app_id: &str, index: usize) -> Color32 {
        let colors = match self.mode {
            ThemeMode::Dark => &APP_COLORS_DARK[..],
            ThemeMode::Light => &APP_COLORS_LIGHT[..],
        };
        let slot = persisted_color(app_id, index);
        colors[slot % colors.len()]
    }
}

pub const APP_COLORS_DARK: [Color32; 14] = [
    Color32::from_rgb(0xf1, 0x94, 0x88),
    Color32::from_rgb(0x59, 0xc9, 0xa6),
    Color32::from_rgb(0xd3, 0xab, 0x54),
    Color32::from_rgb(0xc0, 0x6d, 0x96),
    Color32::from_rgb(0x81, 0xc5, 0x83),
    Color32::from_rgb(0xc1, 0x78, 0x42),
    Color32::from_rgb(0xaf, 0xba, 0x60),
    Color32::from_rgb(0xe8, 0x92, 0xbb),
    Color32::from_rgb(0x5c, 0x9e, 0x5f),
    Color32::from_rgb(0xe9, 0x9d, 0x67),
    Color32::from_rgb(0x2a, 0xa2, 0x81),
    Color32::from_rgb(0xc8, 0x6f, 0x64),
    Color32::from_rgb(0x8a, 0x94, 0x3a),
    Color32::from_rgb(0xac, 0x86, 0x2b),
];

pub const APP_COLORS_LIGHT: [Color32; 14] = [
    Color32::from_rgb(0xbf, 0x60, 0x55),
    Color32::from_rgb(0x00, 0x97, 0x75),
    Color32::from_rgb(0xa2, 0x79, 0x00),
    Color32::from_rgb(0x96, 0x41, 0x6d),
    Color32::from_rgb(0x4b, 0x93, 0x4f),
    Color32::from_rgb(0x97, 0x4c, 0x00),
    Color32::from_rgb(0x7e, 0x88, 0x1e),
    Color32::from_rgb(0xb6, 0x5e, 0x8b),
    Color32::from_rgb(0x2b, 0x75, 0x32),
    Color32::from_rgb(0xb8, 0x69, 0x2c),
    Color32::from_rgb(0x00, 0x79, 0x58),
    Color32::from_rgb(0x9e, 0x42, 0x39),
    Color32::from_rgb(0x62, 0x6a, 0x00),
    Color32::from_rgb(0x83, 0x5b, 0x00),
];

/// Load the system sans and mono fonts, keeping the built-in ones as fallback.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some((name, data)) = system_font("Inter") {
        fonts.font_data.insert(
            name.clone(),
            std::sync::Arc::new(egui::FontData::from_owned(data)),
        );
        if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            list.insert(0, name);
        }
    }
    if let Some((name, data)) = system_font("JetBrains Mono") {
        fonts.font_data.insert(
            name.clone(),
            std::sync::Arc::new(egui::FontData::from_owned(data)),
        );
        if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            list.insert(0, name);
        }
    }
    ctx.set_fonts(fonts);
}

fn system_font(query: &str) -> Option<(String, Vec<u8>)> {
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", query])
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        return None;
    }
    let data = std::fs::read(&path).ok()?;
    let name = std::path::Path::new(&path)
        .file_stem()?
        .to_string_lossy()
        .to_string();
    Some((name, data))
}

/// Apply theme to context
pub fn apply(ctx: &egui::Context, scale: f32) {
    let theme = Theme::from_ctx(ctx);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    let mut visuals = Visuals::dark();

    visuals.panel_fill = theme.ground;
    visuals.window_fill = theme.raised;
    visuals.extreme_bg_color = theme.raised;
    visuals.faint_bg_color = theme.ground;
    visuals.widgets.noninteractive.bg_fill = theme.ground;
    visuals.widgets.noninteractive.weak_bg_fill = theme.ground;
    visuals.widgets.inactive.bg_fill = theme.hover;
    visuals.widgets.hovered.bg_fill = theme.hover;
    visuals.widgets.active.bg_fill = theme.success;
    visuals.widgets.open.bg_fill = theme.hover;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x5f, 0xbf, 0x7f, 60);
    visuals.selection.stroke = Stroke::new(1.0, theme.success);
    visuals.override_text_color = Some(theme.text);
    visuals.weak_text_color = Some(theme.muted);
    visuals.hyperlink_color = theme.success;
    visuals.error_fg_color = theme.danger;
    visuals.warn_fg_color = theme.warning;
    // pointing hand on every interactive widget, everywhere
    visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
    visuals.window_corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);

    style.visuals = visuals;

    // Typography - Inter with tabular figures, fallback to system.
    // The text scale multiplies every size; nothing goes below 13.
    let s = |size: f32| (size * scale).max(13.0);
    style.text_styles = BTreeMap::from([
        (TextStyle::Heading, FontId::proportional(s(15.0))),
        (TextStyle::Body, FontId::proportional(s(15.0))),
        (TextStyle::Button, FontId::proportional(s(13.0))),
        (TextStyle::Small, FontId::proportional(s(13.0))),
        (TextStyle::Monospace, FontId::monospace(s(13.0))),
    ]);

    style.spacing.item_spacing = egui::vec2(12.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(0);
    style.visuals.widgets.inactive.bg_fill = theme.hover;
    style.visuals.widgets.hovered.bg_fill = theme.hover;
    style.visuals.widgets.active.bg_fill = theme.success;

    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
}

/// Format memory in KiB to human readable string
pub fn mib(kb: u64) -> String {
    let m = kb as f64 / 1024.0;
    if m >= 1024.0 {
        format!("{:.2} GiB", (m / 1024.0).floor() * 100.0 / 100.0)
    } else {
        format!("{:.0} MiB", m.round())
    }
}


// App color assignments, persisted in ~/.config/trim/ui.toml under [colors].
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static COLOR_MAP: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();

fn ui_toml_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    std::path::PathBuf::from(home).join(".config/trim/ui.toml")
}

fn load_colors() -> HashMap<String, usize> {
    let mut map = HashMap::new();
    let Ok(text) = std::fs::read_to_string(ui_toml_path()) else {
        return map;
    };
    let mut in_colors = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_colors = line == "[colors]";
            continue;
        }
        if !in_colors || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((name, value)) = line.split_once('=') {
            if let Ok(index) = value.trim().parse::<usize>() {
                map.insert(name.trim().to_string(), index);
            }
        }
    }
    map
}

fn save_colors(map: &HashMap<String, usize>) {
    let path = ui_toml_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // keep the other settings
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let mut out = String::new();
    let mut in_colors = false;
    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_colors = trimmed == "[colors]";
        }
        if in_colors {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    let mut entries: Vec<(&String, &usize)> = map.iter().collect();
    entries.sort_by_key(|(_, index)| **index);
    out.push_str("[colors]\n");
    for (name, index) in entries {
        out.push_str(&format!("{name} = {index}\n"));
    }
    let _ = std::fs::write(path, out);
}

fn persisted_color(name: &str, fallback: usize) -> usize {
    let map = COLOR_MAP.get_or_init(|| Mutex::new(load_colors()));
    let Ok(mut guard) = map.lock() else {
        return fallback;
    };
    if let Some(index) = guard.get(name) {
        return *index;
    }
    // first time: the smallest unused slot
    let mut index = 0;
    while guard.values().any(|v| *v == index) {
        index += 1;
    }
    guard.insert(name.to_string(), index);
    save_colors(&guard);
    index
}