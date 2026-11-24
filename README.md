# trim

Keeps the app you are using fast on low-memory Linux laptops. It puts idle apps on standby (like Android), protects the app you are in, and tells you what it did.

Status: alpha. Tested on this machine (Arch, Hyprland, 7.5 GiB).

## How it works

Trim is a daemon and a few front ends. The daemon is the product; the front ends are views.

- `trimd` — the daemon, runs as a systemd user service, works with no window open.
- `trim` — the terminal UI (`trim`).
- `trim-gui` — the egui window.
- `trim` commands: `trim status`, `trim apps`, `trim run`, `trim wraps`.

## What it does

- Puts idle apps on standby, then freezes them, and moves their memory to compressed swap.
- Protects the focused app with cgroup v2 (`memory.low`).
- Soft caps apps with `memory.high`.
- Says what it did, in one sentence, and can undo it.
- Measures memory stalls from kernel pressure counters (PSI).

## Measured numbers (2026-11-24)

| process | PSS |
|---|---|
| trimd | 13 MiB (measured) |
| trim (terminal UI) | 8 MiB (estimated) |
| trim-gui (window) | 35 MiB (measured on this machine) |

`trim status`:

```
$ ./target/debug/trim status
used: 4.30 of 7.54
pressure: 1.2
stall_s: 142
```

## Install

From release (run as your user):

```
tar -xf dist/trim-v0.1.0.tar.zst
install -m 755 v0.1.0/trim v0.1.0/trimd /usr/bin/
```

Or use the AUR (`trim-git`, `trim-bin`). Build from source:

```
cargo build --workspace --release
```

## Safety

Trim never kills an app by itself. Closing needs a click, a polite close request, a 10 second wait, then a second confirmation for force quit. Trim makes no network connections and sends no telemetry.

## Docs

docs/architecture.md, docs/kernel-requirements.md, docs/memory.md, docs/benchmarks.md.

## Support

See docs/support.md for troubleshooting and bug reports (`trim doctor --report`).
