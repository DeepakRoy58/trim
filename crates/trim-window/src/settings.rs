// User settings persisted to ~/.config/trim/ui.toml.
// Only settings that actually change the window live here.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Settings {
    /// Font scale in percent, 80 to 150 in steps of 10.
    pub text_scale: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { text_scale: 100 }
    }
}

fn path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".config/trim/ui.toml")
}

impl Settings {
    pub fn load() -> Self {
        let mut settings = Self::default();
        let Ok(text) = std::fs::read_to_string(path()) else {
            return settings;
        };
        for line in text.lines() {
            let line = line.trim();
            if let Some(value) = line.strip_prefix("text_scale") {
                if let Some(value) = value.trim_start().strip_prefix('=') {
                    if let Ok(scale) = value.trim().parse::<u32>() {
                        settings.text_scale = scale.clamp(80, 150);
                    }
                }
            }
        }
        settings
    }

    pub fn save(&self) {
        let path = path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let text = format!(
            "# trim window settings\ntext_scale = {}\n",
            self.text_scale
        );
        let _ = std::fs::write(path, text);
    }

    pub fn scale(&self) -> f32 {
        self.text_scale as f32 / 100.0
    }

    pub fn step_up(&mut self) {
        self.text_scale = (self.text_scale + 10).min(150);
        self.save();
    }

    pub fn step_down(&mut self) {
        self.text_scale = self.text_scale.saturating_sub(10).max(80);
        self.save();
    }

    pub fn reset(&mut self) {
        self.text_scale = 100;
        self.save();
    }
}