#!/usr/bin/env bash
# quick smoke: focus the app and screenshot it
hyprctl dispatch focuswindow class:trim-gui 2>/dev/null
sleep 1
grim /tmp/opencode/test.png && ls -la /tmp/opencode/test.png
echo "open the png, then check: sidebar (Overview, Profiles, Crash reports, Setup, Alerts, History), toolbar, bar, app list"
