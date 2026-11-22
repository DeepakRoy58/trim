#!/usr/bin/env bash
set -euo pipefail
# installs trim-apply root-owned; run with sudo during development
install -Dm755 target/debug/trim-apply /usr/lib/trim/trim-apply
install -Dm644 packaging/dev.trim.apply.policy /usr/share/polkit-1/actions/dev.trim.apply.policy
echo "installed"
