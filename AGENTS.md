# trim

product: trim (gui binary: trim, daemon: trimd). keeps a low-end linux laptop smooth.

## purpose
memory and cpu governor for low-end linux laptops. protects the focused app, squeezes background apps, explains every action in plain language.

## architecture
cargo workspace: crates/trim-core (sampling, model, forecast, store), crates/trimd (daemon, unix socket json-lines), apps/trim-gui (tauri 2 + svelte 5 + ts). socket: $XDG_RUNTIME_DIR/trim.sock. config: ~/.config/trim.

## rules
- comments lowercase, short, why not what.
- no em dashes, no emojis.
- ui copy sentence case, plain verbs.
- no placeholder/todo/fake data in shipped path.
- rustfmt + clippy clean (warnings denied). ts strict, svelte-check + eslint clean.
- commit after every working step, never commit broken build.
- binaries: trim, trimd. never use "governor".

## skills loaded
- design-taste-frontend (taste-skill): applied anti-slop discipline. marketing-focused; brief linear-style spec is controlling.
- web-design-guidelines (vercel): rules applied to ui.
- emil-design-eng (emilkowalski): interaction/animation craft.
- appllama-app-design-skill + appllama-usage: build bar (anti-slop, states, one-way flows, motion bar). expo specifics ignored.
- uizze.com, thinkui.xyz: applied anti-slop rules by hand (not installable).
- cursor/plugins: unslop + typescript-best-practices relevant.

## how to run and test
- build core: cargo build -p trim-core
- build daemon: cargo build -p trimd
- run daemon: ./target/debug/trimd (socket /run/user/1000/trim.sock)
- gui dev: cd apps/trim-gui && cargo-tauri dev
- fonts: sf pro display (bundled from /home/deepakroy/sf-pro font). logos: /home/deepakroy/without-text.
- mold not installed (no sudo); default linker used. tauri-cli installed to ~/.local/bin.
- waybar tray not running; phase 7 needs `exec-once = waybar` in hyprland config.
