# changelog

all notable changes to this project will be documented in this file.

the format is based on [keep a changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [semantic versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### changed
- the window is rebuilt as `trim-window` on a column engine: declared order is visual order, priority only hides columns
- real desktop icons per app, with a monogram badge when no icon exists
- interactive memory bar: segment tooltip, row and segment highlight each other, click to jump to the row, cap markers, 500 ms widths
- Limit and Freeze popovers with live numbers; More menu with processes, force quit and copy details; CPU priority
- command menu (Ctrl K), settings page with persisted text scale, first-run screen
- timeline, crash reports and health pages with real data; compact timeline history keeps the window flat in memory
- user protection list (`trim protect`, `trim never-touch`, `trim unprotect`) honored by the daemon
- AppImage build script and refreshed release packaging for `trim-window`

### fixed
- right aligned numbers overflowed their columns into the buttons
- timeline dropped live samples that use `ts_ms`
- freeze now fails honestly when the app cannot be moved into its scope
- charts: captions above the cards, no clipped labels

## [0.1.0] - 2026-11-25

### added
- trimd daemon with PSI-based adaptive event loop (2s/5s)
- trim-proto: API types v1 (JSON lines over unix socket)
- trim-core: sampler (PSI, /proc, thermal, process grouping), policy engine, actions, journal, blackbox, store
- trim-control: limit, freeze, wake, close, resume, release_all, undo_last, run_guarded, reclaim_for_launch
- trim-policy: pure decide() function, rules language parser (limit/freeze with units)
- trim-store: sqlite WAL, tiered history, exec peaks, undo journal
- trim-cli: status, apps, history, report, limit, freeze, wake, close, undo, release, journal, rules, run, wrap, unwrap, stalls, pause, resume, events, notify, tui
- trim-tui: ratatui terminal UI (memory bar, app list, plan card, stalls, keys j/k/l/f/w/u)
- trim-gui: egui native window (overview, apps, timeline, crash reports, health, settings)
- trim-apply: privileged helper with allowlisted operations (pkexec + polkit)
- rules language: limit/freeze with units (GiB/MiB/KiB, s/m/h), idle delays
- trim run/wrap/unwrap: launch guard with reclaim for launch
- blackbox recorder: 1s ring buffer, time-to-OOM estimate, shutdown classification
- undo journal: one sentence per action, undo by id
- trim-policy rules language parser with tests
- trim-apply privileged helper (pkexec + polkit policy dev.trim.apply)
- trimd tray icon (stub), notifications (stub), hooks system
- trim doctor with health checks and fix hints
- CI: fmt, clippy, tests, budget check, commit lint
- release artifacts: tar.zst, SHA256SUMS, AUR packages (trim-bin, trim-git)

### fixed
- trim-tui compilation (ratatui 0.29 API)
- trim-gui icon loading (icon.png in sidebar)
- README logo centered below title
- trimd pause/resume commands

### changed
- README: centered logo below title, removed duplicate description
- LICENSE: Blue Oak Model License 1.0.0
- dist/ now ignored in .gitignore

## [0.0.0] - 2026-11-24

### added
- initial commit: trim-proto, trim-core, trim-policy, trim-store, trim-control, trimd, trim-cli, trim-apply, trim-tui, trim-gui (egui)
