// protected apps never touched.
pub const PROTECTED: &[&str] = &[
    "hyprland", "Hyprland", "pipewire", "pipewire-pulse", "wireplumber",
    "bash", "zsh", "fish", "kitty", "trim", "trimd",
];

pub fn is_protected(name: &str) -> bool {
    PROTECTED.iter().any(|p| name.eq_ignore_ascii_case(p))
}
