// protected apps never touched. Desktop shell components, session services,
// and critical infrastructure that must never be frozen or capped.
pub const PROTECTED: &[&str] = &[
    // Compositors & shells
    "hyprland",
    "Hyprland",
    "sway",
    "kwin_wayland",
    "mutter",
    "gnome-shell",
    "plasmashell",
    // Wayland bars & panels
    "quickshell",
    "waybar",
    "eww",
    "ags",
    "swaync",
    // Notification daemons
    "mako",
    "dunst",
    "swayosd",
    "swayosd-server",
    // Hyprland ecosystem
    "hypridle",
    "hyprlock",
    "hyprpaper",
    "hyprsunset",
    "hyprctl",
    // Audio
    "pipewire",
    "pipewire-pulse",
    "wireplumber",
    "pulseaudio",
    "pipewire-media-session",
    // Input methods
    "fcitx5",
    "ibus-daemon",
    "ibus",
    "fcitx",
    // Clipboard managers
    "wl-paste",
    "wl-copy",
    "cliphist",
    "clipman",
    // Polkit agents
    "polkit-kde-authentication-agent-1",
    "polkit-gnome-authentication-agent-1",
    "polkitd",
    // XDG desktop portals
    "xdg-desktop-portal",
    "xdg-desktop-portal-hyprland",
    "xdg-desktop-portal-gtk",
    "xdg-desktop-portal-kde",
    "xdg-desktop-portal-wlr",
    "xdg-document-portal",
    "xdg-permission-store",
    // System services
    "dbus-daemon",
    "dbus-broker",
    "NetworkManager",
    "bluetoothd",
    "systemd-logind",
    "systemd-userdbd",
    "systemd-journald",
    "systemd-udevd",
    "systemd-timesyncd",
    // Secret/key management
    "gnome-keyring-daemon",
    "ssh-agent",
    "gpg-agent",
    "kwalletd5",
    "kwalletd6",
    // Shells & terminals (never touch)
    "bash",
    "zsh",
    "fish",
    "kitty",
    "alacritty",
    "wezterm",
    "foot",
    // Trim itself
    "trim",
    "trimd",
    "trim-gui",
    "trim-window",
    "trim-tui",
    "trim-apply",
    // Display/GPU
    "Xwayland",
    "Xorg",
    "nvidia-settings",
];

pub fn is_protected(name: &str) -> bool {
    if PROTECTED.iter().any(|p| name.eq_ignore_ascii_case(p)) {
        return true;
    }
    matches!(user_kind(name).as_deref(), Some("protect") | Some("never"))
}

/// The owner explicitly allowed standby for this app.
pub fn allows_standby(name: &str) -> bool {
    user_kind(name).as_deref() == Some("standby")
}

// User protection list: ~/.config/trim/protected.txt with one entry per line,
// either "protect NAME" or "never NAME". Cached for a few seconds because it is
// consulted per process on every sample.
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

struct UserCache {
    at: Instant,
    entries: Vec<(String, String)>, // (kind, name)
}

static USER_CACHE: OnceLock<Mutex<Option<UserCache>>> = OnceLock::new();

fn user_path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".config/trim/protected.txt"))
}

fn read_entries() -> Vec<(String, String)> {
    let Some(path) = user_path() else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (kind, name) = line.split_once(' ')?;
            Some((kind.to_string(), name.trim().to_string()))
        })
        .collect()
}

fn user_entries() -> Vec<(String, String)> {
    let cache = USER_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = match cache.lock() {
        Ok(g) => g,
        Err(_) => return read_entries(),
    };
    if let Some(c) = guard.as_ref() {
        if c.at.elapsed() < Duration::from_secs(3) {
            return c.entries.clone();
        }
    }
    let entries = read_entries();
    *guard = Some(UserCache {
        at: Instant::now(),
        entries: entries.clone(),
    });
    entries
}

/// The user's own protection kind for an app: "protect" or "never".
pub fn user_kind(name: &str) -> Option<String> {
    user_entries()
        .into_iter()
        .find(|(_, n)| n.eq_ignore_ascii_case(name))
        .map(|(kind, _)| kind)
}

/// Add, change or clear (None) the user's protection for an app.
pub fn set_user_entry(name: &str, kind: Option<&str>) -> std::io::Result<()> {
    let mut entries = read_entries();
    entries.retain(|(_, n)| !n.eq_ignore_ascii_case(name));
    if let Some(kind) = kind {
        entries.push((kind.to_string(), name.to_string()));
    }
    if let Some(path) = user_path() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = String::from("# apps Trim never touches: protect NAME or never NAME\n");
        for (kind, entry) in &entries {
            text.push_str(&format!("{kind} {entry}\n"));
        }
        std::fs::write(path, text)?;
    }
    if let Some(cache) = USER_CACHE.get() {
        if let Ok(mut guard) = cache.lock() {
            *guard = None;
        }
    }
    Ok(())
}
