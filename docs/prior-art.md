# prior art

this document surveys existing tools that manage memory on linux. trim is different because it combines focus-aware protection, pressure-aware action, autonomy, explanation, and undo in one tool.

## earlyoom / nohang / systemd-oomd

| tool | mechanism | focus aware | explains | undo |
|---|---|---|---|---|
| earlyoom | kills when MemAvailable < threshold | no | no | no |
| nohang | kills via PSI / MemAvailable | no | no | no |
| systemd-oomd | kills via PSI + cgroup delegation | no | no | no |

all three are **reactive killers** - they wait until memory is critically low, then kill a process. they don't protect the focused app, they don't slow apps down first, and they don't explain or undo.

## ananicy-cpp / uresourced

| tool | mechanism | focus aware | explains | undo |
|---|---|---|---|---|
| ananicy-cpp | nice/ionice/cpu cgroups per rule | no | no | no |
| uresourced (fedora) | gives focused app cpu/memory priority via systemd | yes (via dbus) | no | no |

`uresourced` is the closest prior art - it protects the focused app via systemd. but it doesn't manage memory pressure proactively, doesn't freeze/reclaim, and has no undo or user-facing explanation.

## psi-notify / memavaild / senpai (meta)

| tool | mechanism | focus aware | explains | undo |
|---|---|---|---|---|
| psi-notify | notifies on PSI changes | no | no | no |
| memavaild | monitors MemAvailable, can run commands | no | no | no |
| meta senpai/TMO | PSI-driven proactive reclaim | no | internal | no |

meta's TMO paper describes proactive reclaim using PSI - the kernel reclaims memory *before* OOM. trim applies this idea per-app with focus protection and user-facing explanation.

## android / chromeos / macos / windows

| system | mechanism |
|---|---|
| android | cached app freezer (cgroup.freeze + reclaim), LMK (low memory killer) |
| chromeos | memory pressure signals, tab discarding, zram |
| macos | app nap (timer coalescing, nap), memory compression |
| windows | memory compression, efficiency mode (ecoqos) |

android's cached app freezer is the closest model: apps go to cached (frozen) state, memory reclaimed via compaction. trim brings this to desktop linux with focus protection and undo.

## browser tab discarding

chrome/firefox discard background tabs (freeze + discard). trim applies the same idea at the OS level: entire apps, not just tabs, with focus protection and undo.

## what trim does differently

1. **focus-aware** - focused app gets `memory.low` protection, never frozen
2. **pressure-aware** - acts on PSI *before* memory runs out, not after
3. **autonomous** - acts without clicks; `trim run` makes room before launch
4. **explains** - every action logged with one sentence in journal
5. **undo** - `trim undo` reverses last action; `trim release` releases all
6. **explains standby** - "froze firefox after 12min idle while pressure was Rising. moved 310MiB to compressed swap."