# trim architecture

## overview

trim is a memory management system for low-memory linux laptops. it consists of four main components that communicate over a unix socket:

```
┌─────────────────┐     unix socket      ┌─────────────────┐
│   trim-window      │ ◄──────────────────► │      trimd      │
│  (egui window)  │    json lines        │   (daemon)      │
└─────────────────┘                      └────────┬────────┘
                                                  │
                    ┌─────────────────────────────┼─────────────────────────────┐
                    ▼                             ▼                             ▼
            ┌───────────────┐             ┌───────────────┐             ┌───────────────┐
            │  trim-cli     │             │  trim-apply   │             │  trim-proto   │
            │  (terminal)   │             │  (privileged) │             │  (shared)     │
            └───────────────┘             └───────────────┘             └───────────────┘
```

## components

### trimd (daemon)
- runs as systemd user service
- reads PSI memory pressure from `/proc/pressure/memory` and user cgroup
- reads process info from `/proc` (stat, statm, smaps_rollup, cgroup)
- tracks focus via Hyprland socket2
- groups processes into apps (by executable, desktop file, cgroup)
- applies policies: limit (memory.high), freeze (cgroup.freeze), reclaim (memory.reclaim)
- maintains undo journal (jsonl)
- exposes JSON lines API over unix socket at `$XDG_RUNTIME_DIR/trim.sock`
- adaptive event loop: 2s when pressure > 10, 5s when calm

### trim-cli
- single binary with CLI and TUI (`trim tui`)
- commands: `status`, `apps`, `history`, `report`, `limit`, `freeze`, `wake`, `close`, `undo`, `release`, `journal`, `stalls`, `rules`, `run`, `wrap`, `unwrap`, `pause`, `resume`, `events`, `tui`
- connects to daemon via unix socket

### trim-window
- native egui window (no webview)
- pages: overview, apps, timeline, crash reports, health, settings
- memory bar with colored segments per app
- hover actions on app rows (limit, freeze, close, more)

### trim-apply
- privileged helper invoked via pkexec
- allowlisted operations: install packages, write config files, enable/disable services, set sysctl
- polkit policy: `dev.trim.apply`

### trim-proto
- shared API types (v1)
- request/reply JSON with version field

### trim-core
- sampler: reads /proc, PSI, thermal, process grouping
- policy: pure function `decide(state) -> actions`
- actions: cgroup operations (limit, freeze, reclaim, protect)
- journal: undo log (jsonl)
- blackbox: ring buffer (1s samples, 1 hour)
- store: sqlite (WAL), tiered history, exec peaks
- doctor: health checks with fix hints

### trim-policy
- pure function `decide(apps, pressure) -> actions`
- standby engine: active → idle (2min) → standby (10min + pressure)
- keep-awake signals: audio, tray icon, inhibitors, recent CPU/disk, visible window
- rules engine: `when focus="app" { limit "app" to 2GiB; freeze "app" after 10m idle }`

### trim-control
- dry-run mode (`TRIM_DRY_RUN=1`)
- effects: limit, freeze, reclaim, protect, release, undo
- launch guard: `trim run -- <cmd>` makes room before starting

### trim-proto
- API v1: request/response JSON lines over unix socket
- methods: status, apps, plan, history, limit, freeze, wake, close, undo, explain, stalls, doctor, fix, pause, resume, settings, events

### trim-apply
- privileged helper at `/usr/lib/trim/trim-apply`
- allowlisted operations only (packages, paths, services, sysctl)
- invoked via pkexec with polkit policy

## data flow

1. `trimd` wakes every 2s/5s, samples system state
2. samples pushed to `latest` arc<mutex>, blackbox ring buffer, sqlite
3. rules evaluated via `trim-policy::decide()` → actions
4. actions applied via `trim-control` → cgroup writes, journal entries
5. frontends (`trim`, `trim-window`) poll socket for `sample`, `history`, `plan`, `stalls`, `actions`, `rules`, `doctor`
6. user actions (limit, freeze, etc.) sent as JSON commands to daemon

## storage

- config: `~/.config/trim/` (config.toml, apps.toml, hooks/)
- state: `~/.local/state/trim/` (trim.db, blackbox.jsonl, journal.jsonl, actions.json, rules-state.json)
- socket: `$XDG_RUNTIME_DIR/trim.sock`
- history tiers: 1s/15min, 10s/6h, 60s/7d (average + max)

## security

- no network connections
- no telemetry
- privileged ops only via allowlisted `trim-apply` via polkit
- never kills apps automatically
- focused app and protected apps never touched