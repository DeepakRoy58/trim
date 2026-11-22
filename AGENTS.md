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
- design-taste-frontend, web-design-guidelines, emil-design-eng, appllama, cursor/plugins: applied by hand.

## how to run and test
- build core: cargo build -p trim-core
- build daemon: cargo build -p trimd
- run daemon: ./target/debug/trimd
- gui: cd apps/trim-gui/web && npm run build && cd ../src-tauri && cargo build && ./target/debug/trim-gui
## stack
next.js static export in tauri 2, react 18, ts strict. psi thresholds: calm <10, busy 10-25, tight >25 (some avg10). deps justified in cargo.toml and package.json.

## fonts
sf pro from system only, never bundled. *.otf *.ttf *.woff2 named SF* are gitignored. fallback Inter. letter-spacing -0.01em at 14-19px, -0.02em at 20px+.

## tokens
light only. ground #f7f8f8, sidebar #f1f2f5, panel #ffffff, hover #eceef2, line #e2e4e9, text #0f1011, muted #62666d, ember gradient 160deg #f7b25a to #ee7f3c. app colors: focused #ee7f3c, then #52b4c4 #bb87fc #4cb782 #d9a82b #c85a9a #8fb83a #b79a6a #8a93a3, other #b8bcc6, system #d3d6dc. ember scope: only focused app square/segment/bar/tag, primary buttons, 3x16 nav indicator, active profile dot. no blue (hue 205-260).

## git workflow (v4.3)
all work via pull requests in private repo trim. never push to main directly.
loop: git switch main && git pull; git switch -c {type}-{short-name}; commit+push each step; cargo check + tsc --noEmit before commit; gh pr create --title "..." --body "..."; gh pr merge --merge --delete-branch; git switch main && git pull. tell pr number and merge hash. keep prs small (1-5 commits). co-author trailer only when a real co-author is provided.
