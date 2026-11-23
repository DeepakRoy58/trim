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

On a 7.5 GiB laptop, Arch, Hyprland, 2026-11-23 (see docs/memory.md for the table). Trim uses roughly 232 MiB with the window open, trimd and trim-gui combined. WebKit window wakeups are high on this display.

See scripts/check-budget.sh for the current measurement and budgets.
