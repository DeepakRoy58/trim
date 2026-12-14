#!/usr/bin/env bash
# build-appimage.sh - package the window as a single AppImage.
# needs: cargo, mksquashfs (squashfs-tools), appimagetool, desktop-file-validate
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
out="${1:-$root/dist}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo build --release -p trim-window --manifest-path "$root/Cargo.toml"

appdir="$work/Trim.AppDir"
mkdir -p "$appdir/usr/bin"
cp "$root/target/release/trim-window" "$appdir/usr/bin/"
cp "$root/assets/icons/128x128.png" "$appdir/trim-window.png"
cat > "$appdir/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/trim-window" "$@"
RUN
chmod +x "$appdir/AppRun"
cat > "$appdir/trim-window.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Trim
Comment=Memory manager for low-memory Linux laptops
Exec=trim-window
Icon=trim-window
Categories=System;Monitor;
Terminal=false
DESKTOP
desktop-file-validate "$appdir/trim-window.desktop"

tool="${APPIMAGETOOL:-appimagetool}"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}" \
    "$tool" "$appdir" "$out/Trim-x86_64.AppImage"
sha256sum "$out/Trim-x86_64.AppImage"
