# trim

keep a low-end linux laptop smooth.

## build
```
cargo build -p trim-core
cargo build -p trimd
cd apps/trim-gui && cargo build
```

## run
```
./target/debug/trimd &
cd apps/trim-gui/src-tauri && ./target/debug/trim-gui
```

## install
see packaging/install.sh

## appimage
best effort; unreliable on arch. supported path is the release binary plus PKGBUILD.

## measured memory (PSS)



See scripts/check-budget.sh for the current measurement and budgets.

## status: alpha

Tested on this machine (Arch, Hyprland, 7.5 GiB). The daemon is the product. The terminal UI (`trim`) and the window (egui) are frontends.

## measured numbers (2026-11-24, see scripts/measure-self.sh and docs/memory.md)

- trimd: see docs/memory.md (post: 0-13 MiB)
- trim (terminal UI): see docs/memory.md
- trim-gui (egui window): 35 MiB PSS (measured on this machine, 0-10 min open)



See: docs/kernel-requirements.md, docs/memory.md.
