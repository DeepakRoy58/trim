# trim

product: trim (gui binary: trim, daemon: trimd). keeps a low-end linux laptop smooth.

## purpose
memory and cpu manager for low-end linux laptops. protects the focused app, squeezes background apps, explains every action in plain language.

## architecture
cargo workspace: crates/trim-core (sampling, model, forecast, store), crates/trimd (daemon, unix socket json-lines), apps/trim-gui (tauri 2 + next.js static export). socket: $XDG_RUNTIME_DIR/trim.sock. config: ~/.config/trim.

## rules
- comments lowercase, short, why not what.
- no em dashes, no emojis.
- ui text sentence case, plain verbs.
- no placeholder/todo/fake data in shipped path.
- rustfmt + clippy clean (warnings denied). ts strict, eslint clean, vitest passing.
- commit after every working step, never commit broken build.
- binaries: trim, trimd. never use "governor".

## skills loaded
- design-taste-frontend, web-design-guidelines, emil-design-eng, appllama-app-design-skill, appllama-usage: applied by hand.
- uizze.com, thinkui.xyz: anti-slop rules by hand.

## how to run and test
- build core: cargo build -p trim-core
- build daemon: cargo build -p trimd
- run daemon: ./target/debug/trimd
- gui: cd apps/trim-gui && npm run build && cd src-tauri && cargo build && ./target/debug/trim-gui
- fonts: inter via @fontsource-variable/inter
