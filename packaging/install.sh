#!/bin/sh
set -e
cargo build --release -p trimd
cd apps/trim-gui && cargo tauri build && cd ../..
install -Dm755 target/release/trimd /usr/local/bin/trimd
install -Dm755 target/release/trim /usr/local/bin/trim
mkdir -p ~/.config/systemd/user
cat > ~/.config/systemd/user/trimd.service <<'UNIT'
[Unit]
Description=trim daemon
[Service]
ExecStart=/usr/local/bin/trimd
Restart=on-failure
[Install]
WantedBy=default.target
UNIT
systemctl --user daemon-reload
systemctl --user enable --now trimd
echo "trim installed. run trim to open the gui."
