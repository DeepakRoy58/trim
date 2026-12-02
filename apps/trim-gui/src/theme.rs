// light theme and the colors from the design tokens.
use std::collections::BTreeMap;

use egui::{Color32, Context, FontId, Stroke, TextStyle, Visuals};

pub const GROUND: Color32 = Color32::from_rgb(0xf7, 0xf8, 0xf8);
pub const SIDEBAR: Color32 = Color32::from_rgb(0xf1, 0xf2, 0xf5);
pub const PANEL: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const HOVER: Color32 = Color32::from_rgb(0xec, 0xee, 0xf2);
pub const LINE: Color32 = Color32::from_rgb(0xe2, 0xe4, 0xe9);
pub const TEXT: Color32 = Color32::from_rgb(0x0f, 0x10, 0x11);
pub const MUTED: Color32 = Color32::from_rgb(0x62, 0x66, 0x6d);
pub const EMBER: Color32 = Color32::from_rgb(0xee, 0x7f, 0x3c);
pub const EMBER_SOFT: Color32 = Color32::from_rgb(0xfd, 0xef, 0xe5);
pub const SYSTEM: Color32 = Color32::from_rgb(0xd3, 0xd6, 0xdc);
pub const OTHER: Color32 = Color32::from_rgb(0xb8, 0xbc, 0xc6);
pub const GOOD: Color32 = Color32::from_rgb(0x4c, 0xb7, 0x82);
pub const WARN: Color32 = Color32::from_rgb(0xd9, 0xa8, 0x2b);
pub const DANGER: Color32 = Color32::from_rgb(0xc0, 0x45, 0x45);
pub const TRANSPARENT: Color32 = Color32::TRANSPARENT;

pub fn color(hex: &str) -> Color32 {
    let raw = hex.trim_start_matches('#');
    u32::from_str_radix(raw, 16)
        .map(|v| Color32::from_rgb((v >> 16 & 255) as u8, (v >> 8 & 255) as u8, (v & 255) as u8))
        .unwrap_or(OTHER)
}

/// load a font from the system through fontconfig. nothing is bundled.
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

/// use the system sans and mono fonts, with the built in ones as fallback.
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

pub fn apply(ctx: &Context) {
    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    let mut visuals = Visuals::light();
    visuals.panel_fill = GROUND;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = PANEL;
    visuals.faint_bg_color = GROUND;
    visuals.widgets.noninteractive.bg_fill = GROUND;
    visuals.widgets.noninteractive.weak_bg_fill = GROUND;
    visuals.widgets.inactive.bg_fill = HOVER;
    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.active.bg_fill = EMBER;
    visuals.widgets.open.bg_fill = HOVER;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xee, 0x7f, 0x3c, 60);
    visuals.selection.stroke = Stroke::new(1.0, EMBER);
    visuals.override_text_color = Some(TEXT);
    visuals.weak_text_color = Some(MUTED);
    visuals.hyperlink_color = EMBER;
    visuals.error_fg_color = DANGER;
    visuals.warn_fg_color = WARN;
    style.visuals = visuals;

    // no text below 13px.
    style.text_styles = BTreeMap::from([
        (TextStyle::Heading, FontId::proportional(20.0)),
        (TextStyle::Body, FontId::proportional(14.0)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Small, FontId::proportional(13.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]);
    style.spacing.item_spacing = egui::vec2(12.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(0);
    ctx.set_style_of(egui::Theme::Light, style);
}
