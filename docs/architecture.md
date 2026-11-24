# architecture

- daemon: trimd, reads /proc and /sys/fs/cgroup, listens on $XDG_RUNTIME_DIR/trim.sock
- crates: trim-proto, trim-core, trim-policy, trim-store, trim-control, trimd, trim, trim-apply, apps/trim-gui
- events: PSI triggers on the user cgroup, Hyprland socket2, D-Bus.
