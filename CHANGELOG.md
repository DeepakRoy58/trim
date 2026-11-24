# Changelog

## 0.1.0

### Added
- trimd: daemon with event loop, PSI triggers, adaptive scan
- trim: terminal UI (`trim`)
- trim-gui: egui window (Overview, sidebar, memory bar, app list, history chart)
- trim-core: sampling, process grouping, cgroup controls, freeze with reclaim
- trim-policy, trim-control, trim-apply, trim-cli, trim-proto

### Measured (2026-11-24, this machine)
- trimd: ~13 MiB PSS (calm)
- trim-gui: ~35 MiB PSS

### Alpha
- requires a modern Arch, Hyprland. Not all compositors supported yet.
