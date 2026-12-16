// Owner settings the daemon and the window share: ~/.config/trim/settings.toml.
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct OwnerSettings {
    /// ask: ask before acting, auto: act, tell: only report
    pub ask_mode: String,
    /// memory pressure (some avg10) above which Trim acts
    pub threshold_pct: u32,
}

impl Default for OwnerSettings {
    fn default() -> Self {
        Self {
            ask_mode: "ask".into(),
            threshold_pct: 25,
        }
    }
}

pub fn path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".config/trim/settings.toml")
}

impl OwnerSettings {
    pub fn load() -> Self {
        let mut s = Self::default();
        let Ok(text) = std::fs::read_to_string(path()) else {
            return s;
        };
        for line in text.lines() {
            let line = line.trim();
            if let Some((key, value)) = line.split_once('=') {
                let value = value.trim().trim_matches('"');
                match key.trim() {
                    "ask_mode" => s.ask_mode = value.to_string(),
                    "threshold_pct" => {
                        if let Ok(v) = value.parse::<u32>() {
                            s.threshold_pct = v.clamp(5, 90);
                        }
                    }
                    _ => {}
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let path = path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let text = format!(
            "# trim settings\nask_mode = \"{}\"\nthreshold_pct = {}\n",
            self.ask_mode, self.threshold_pct
        );
        let _ = std::fs::write(path, text);
    }

    pub fn asks(&self) -> bool {
        self.ask_mode == "ask"
    }

    pub fn acts(&self) -> bool {
        self.ask_mode != "tell"
    }
}
