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
    "trim-tui",
    "trim-apply",
    // Display/GPU
    "Xwayland",
    "Xorg",
    "nvidia-settings",
];

pub fn is_protected(name: &str) -> bool {
    PROTECTED.iter().any(|p| name.eq_ignore_ascii_case(p))
}
