// crash detection via marker file.
use std::path::PathBuf;

pub fn marker_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".config/trim/running.marker")
}

pub fn mark_start() {
    let p = marker_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(p, "1");
}

pub fn mark_clean_exit() {
    let _ = std::fs::remove_file(marker_path());
}

pub fn was_unclean() -> bool {
    marker_path().exists()
}

pub fn likely_cause(temp: Option<f64>, pressure: f64) -> &'static str {
    if let Some(t) = temp {
        if t > 90.0 {
            return "thermal";
        }
    }
    if pressure > 90.0 {
        return "memory";
    }
    "unknown"
}
