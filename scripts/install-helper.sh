#!/usr/bin/env bash
# install-helper.sh - installs trim-apply and polkit policy
# run as root or with sudo

set -euo pipefail

HELPER_PATH="/usr/lib/trim/trim-apply"
POLICY_PATH="/usr/share/polkit-1/actions/dev.trim.apply.policy"
SERVICE_PATH="/usr/lib/systemd/user/trim.service"

echo "installing trim-apply to $HELPER_PATH"
install -Dm755 target/release/trim-apply "$HELPER_PATH"

echo "installing polkit policy to $POLICY_PATH"
install -Dm644 packaging/dev.trim.apply.policy "$POLICY_PATH"

echo "installing systemd user service to $SERVICE_PATH"
install -Dm644 packaging/trim.service "$SERVICE_PATH"

echo "reloading polkit"
systemctl reload polkit 2>/dev/null || true

echo "enabling trimd user service"
systemctl --user daemon-reload
systemctl --user enable --now trim.service

echo "done. trimd is now running as a user service."