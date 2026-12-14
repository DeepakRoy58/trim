// Real application icons: desktop entry Icon= resolved to a file, loaded as
// an egui texture and cached by app name.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use eframe::egui::{self, ColorImage};

static DESKTOP_ICONS: OnceLock<HashMap<String, String>> = OnceLock::new();

/// name (lowercase) and desktop file stem -> Icon= value
fn desktop_icon_map() -> &'static HashMap<String, String> {
    DESKTOP_ICONS.get_or_init(|| {
        let mut map = HashMap::new();
        let home = std::env::var("HOME").unwrap_or_default();
        let dirs = [
            "/usr/share/applications".to_string(),
            format!("{home}/.local/share/applications"),
            "/var/lib/flatpak/exports/share/applications".to_string(),
        ];
        for dir in dirs {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e != "desktop").unwrap_or(true) {
                    continue;
                }
                let Ok(content) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let mut name = None;
                let mut icon = None;
                let mut wm_class = None;
                let mut exec = None;
                for line in content.lines() {
                    if line.starts_with('[') && line != "[Desktop Entry]" {
                        break;
                    }
                    if let Some(v) = line.strip_prefix("Name=") {
                        name.get_or_insert(v.to_string());
                    } else if let Some(v) = line.strip_prefix("Icon=") {
                        icon.get_or_insert(v.to_string());
                    } else if let Some(v) = line.strip_prefix("StartupWMClass=") {
                        wm_class.get_or_insert(v.to_string());
                    } else if let Some(v) = line.strip_prefix("Exec=") {
                        exec.get_or_insert(v.to_string());
                    }
                }
                let Some(icon) = icon else { continue };
                if let Some(name) = name {
                    map.insert(name.to_lowercase(), icon.clone());
                }
                if let Some(wm) = wm_class {
                    map.insert(wm.to_lowercase(), icon.clone());
                }
                if let Some(stem) = path.file_stem() {
                    map.insert(stem.to_string_lossy().to_lowercase(), icon.clone());
                }
                if let Some(exe) = exec {
                    if let Some(first) = exe.split_whitespace().next() {
                        if let Some(stem) = std::path::Path::new(first).file_name() {
                            map.insert(stem.to_string_lossy().to_lowercase(), icon);
                        }
                    }
                }
            }
        }
        map
    })
}

/// Resolve an icon name to a bitmap file we can load (png).
fn resolve_icon(icon: &str) -> Option<PathBuf> {
    if icon.starts_with('/') {
        let p = PathBuf::from(icon);
        return p.exists().then_some(p);
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let roots = [
        "/usr/share/icons".to_string(),
        format!("{home}/.local/share/icons"),
        format!("{home}/.icons"),
    ];
    let themes = ["hicolor", "Papirus", "Adwaita", "breeze", "Yaru"];
    let sizes = ["64x64", "48x48", "128x128", "256x256", "32x32", "scalable"];
    let cats = ["apps", "status", "devices", "places"];
    for root in &roots {
        for theme in themes {
            for size in sizes {
                for cat in cats {
                    for ext in ["png", "xpm"] {
                        let p = PathBuf::from(format!(
                            "{root}/{theme}/{size}/{cat}/{icon}.{ext}"
                        ));
                        if p.exists() {
                            return Some(p);
                        }
                    }
                }
            }
        }
    }
    for candidate in [
        format!("/usr/share/pixmaps/{icon}.png"),
        format!("/usr/share/pixmaps/{icon}.xpm"),
    ] {
        let p = PathBuf::from(candidate);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Find the icon of an app by its group name.
pub fn icon_path(app_name: &str) -> Option<PathBuf> {
    let map = desktop_icon_map();
    let key = app_name.to_lowercase();
    let icon = map.get(&key).or_else(|| {
        map.iter()
            .find(|(k, _)| !k.is_empty() && (key.contains(k.as_str()) || k.contains(&key)))
            .map(|(_, v)| v)
    })?;
    resolve_icon(icon)
}

/// Texture cache, lives in the row action state.
#[derive(Default)]
pub struct IconCache {
    textures: HashMap<String, Option<egui::TextureHandle>>,
}

impl IconCache {
    pub fn texture(&mut self, ctx: &egui::Context, app_name: &str) -> Option<&egui::TextureHandle> {
        if !self.textures.contains_key(app_name) {
            let texture = icon_path(app_name).and_then(|path| load_texture(ctx, &path));
            self.textures.insert(app_name.to_string(), texture);
        }
        self.textures.get(app_name).and_then(|t| t.as_ref())
    }
}

fn load_texture(ctx: &egui::Context, path: &PathBuf) -> Option<egui::TextureHandle> {
    let image = image::open(path).ok()?;
    let rgba = image.to_rgba8();
    let (w, h) = rgba.dimensions();
    let color = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
    Some(ctx.load_texture(
        path.to_string_lossy().to_string(),
        color,
        egui::TextureOptions::LINEAR,
    ))
}