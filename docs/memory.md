# Memory measurements

Trim exists to save memory, so it must be small. These are the numbers on the
machine it was built for: a 7.5 GiB RAM laptop, 4 threads, Arch Linux, Hyprland.

## Method

`scripts/measure-self.sh` samples each Trim process for a while and reports:

- **PSS** from `/proc/{pid}/smaps_rollup` - shared pages are divided between the
  processes that map them, so the sum over processes is the real cost.
- **RSS** from the same file - what plain `top` shows; it counts shared pages
  once per process, so it overstates totals.
- **wakeups** - the delta of voluntary plus nonvoluntary context switches per
  five seconds. A low number means the process sleeps when nothing happens.
- **CPU** from `/proc/{pid}/stat` utime plus stime.

The sidebar footer ("Trim uses") shows the PSS total of every Trim process; its
tooltip lists them one by one.

## Current (window open, idle)

| process | PSS | RSS |
|---|---|---|
| trimd | 7.5 MiB | 10 MiB |
| trim-window | 34.5 MiB | 72 MiB |
| **Total Trim** | **42 MiB** | |

The window dominates; the daemon is a few MiB. The memory bar, charts and icons
are the window's main allocations, and egui keeps the CPU near zero when
nothing changes because it only repaints on events.

## Targets

| component | target |
|---|---|
| trimd | 12 MiB |
| trim (CLI) | 8 MiB |
| trim-window | 60 MiB |

CI enforces budgets of target plus 10 percent on every release build
(`Release build and size budget` job).

## Why this matters

On a laptop with 7.5 GiB, a window that costs 300 MiB is 4 percent of the RAM
before it has done anything. Trim's window stays in the tens of MiB so the tool
that saves memory does not eat it.
