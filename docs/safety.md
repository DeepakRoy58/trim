# trim safety

## what trim touches

- cgroup v2: creates per-app scopes under `user.slice/user-<uid>.slice/app.slice/app-trim-<app>.scope`
- sets `memory.high` (soft limit), `memory.low` (protection), `cgroup.freeze` (standby)
- uses `memory.reclaim` to move cold pages to compressed swap
- reads `/proc` (stat, statm, smaps_rollup, cgroup, io)
- reads PSI from `/proc/pressure/memory` and user cgroup `memory.pressure`
- reads focus from Hyprland socket2
- writes undo journal to `~/.local/state/trim/journal.jsonl`
- stores history in `~/.local/state/trim/trim.db` (sqlite WAL)
- writes config to `~/.config/trim/` (config.toml, apps.toml)
- runs hooks from `~/.config/trim/hooks/` (user scripts)

## what trim never touches

- **never kills apps** - never sends SIGKILL or SIGTERM automatically
- **never touches compositor** (Hyprland, etc.)
- **never touches audio** (PipeWire, PulseAudio)
- **never touches login shell**
- **never touches focused app** (protected by `memory.low`)
- **never touches itself** (trimd, trim-window, trim are protected)
- **never touches user-marked "Never touch" apps**

## what trim cannot protect against

- **frozen app misses events** - a chat app without a tray icon can miss messages while frozen. automatic standby skips apps with tray icons, audio, inhibitors, or recent activity.
- **tight cap causes stalls** - an app capped below its working set will stall while loading pages back from compressed swap.
- **kernel requirements** - needs cgroup v2, PSI (4.20+), memory.reclaim (5.19+), delegated controllers. some distros don't delegate all controllers to user slice by default.
- **compressed swap limits** - reclaim only recovers what fits in zram/swap. if swap is full, reclaim stalls.
- **no preload** - waking an app doesn't preload pages; it unfreezes and lets the app fault pages back in.

## undo journal

every action is recorded in `~/.local/state/trim/journal.jsonl` (jsonl, max 2000 entries):

```json
{
  "ts": 1700000000,
  "kind": "limit",
  "app": "firefox",
  "group_id": "firefox",
  "sentence": "Capped firefox at 2GiB while code was focused.",
  "prev_cap": 4294967296
}
```

`trim undo` reverses the last action. `trim release` releases all limits and freezes.

## privileged helper (trim-apply)

`trim-apply` runs via pkexec with polkit policy `dev.trim.apply`. it only accepts these operations:

- `install_package` - from allowlist: `earlyoom`, `zram-generator`, `systemd-zram-generator`
- `write_file` - to allowlisted paths: `/etc/systemd/zram-generator.conf`, `/etc/sysctl.d/99-trim.conf`
- `enable_service` / `disable_service` - from allowlist: `earlyoom.service`, `systemd-zram-generator.service`, `trim.service`
- `set_sysctl` - allowlisted keys: `vm.swappiness`, `vm.vfs_cache_pressure`, `vm.dirty_ratio`, `vm.dirty_background_ratio`

every operation is validated against the allowlist before execution. files are backed up to `~/.local/share/trim/backups/` before modification.