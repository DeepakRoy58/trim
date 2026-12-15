#!/bin/sh
# install Trim for the current user without a package manager
set -e
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --release --workspace
install -Dm755 target/release/trimd ~/.local/bin/trimd
install -Dm755 target/release/trim ~/.local/bin/trim
install -Dm755 target/release/trim-tui ~/.local/bin/trim-tui
install -Dm755 target/release/trim-window ~/.local/bin/trim-window
install -Dm644 packaging/trim.desktop ~/.local/share/applications/trim.desktop
mkdir -p ~/.config/systemd/user
install -Dm644 packaging/trim.service ~/.config/systemd/user/trimd.service
systemctl --user daemon-reload
systemctl --user enable --now trimd
echo "trim installed. run trim-window to open the window."
