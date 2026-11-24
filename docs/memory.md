# Memory measurements

Machine: 7.5 GiB RAM laptop, Arch, Hyprland. Date: Nov 23 2026.

Method: scripts/measure-self.sh. PSS from /proc/{pid}/smaps_rollup, RSS from statm, wakeups from /proc/{pid}/status ctxt switches (voluntary + nonvoluntary, delta per 5s).

## Baseline (before fixes, window open on Overview)

| process | PSS | RSS | wakeups/5s |
|---|---|---|---|
| trimd | 39 MB | 41 MB | 7060 |
| trim-gui (Trim window) | 128 MB | 207 MB | 12902 |
| WebKitWebProcess + WebKitNetworkProcess + GPU | 159 MB | 253 MB | 119473 |
| **Total Trim** | **326 MB** | | |

Footer "Trim uses" shows the PSS total of trimd + trim-gui + helpers = 326 MB.

Notable: trim-gui PSS 128 MB (WebKit window page), WebKit helper wakeups very high (~400/sec, compositor on this display).

Window closed target: 25 MiB or less. Window open target: 150 MiB or less, stretch 120.

## After first fixes (daemon adaptive scan, sqlite wals/normal)

| process | PSS before | PSS after | notes |
|---|---|---|---|
| trimd | 39 MB | 4 MB | adaptive scan 5s calm, sqlite pragmas |
| trim-gui | 128 MB | 124 MB | |
| WebKit | 159 MB | 155 MB | |
| **Total Trim** | **326 MB** | **283 MB** | |

## Three biggest costs
1. WebKit window page (trim-gui + WebKit ~279 MB): the single-HTML app loaded in WebKit with all charts.
2. WebKit wakeups ~300/sec: compositor on this display.
3. trimd used to spawn subprocesses per scan; now fixed to a thread + socket.

## WebKit settings experiment (v4.11 Part 2)
Env vars: WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1

| process | before (290) | after |
|---|---|---|
| trimd | 4 | 5 |
| trim-gui | 124 | 85 |
| WebKit | 155 | 142 |
| **Total Trim** | **290** | **232** |

Charts and animations still render (verified visually earlier). Both DMABUF and compositing disabled.

## Honest current (2026-11-23, window open on Overview, WEBKIT_DISABLE_DMABUF_RENDERER=1, WEBKIT_DISABLE_COMPOSITING_MODE=1)

| process | PSS |
|---|---|
| trimd | 29 MB |
| trim-gui (Trim window) | 128 MB |
| WebKit helper (WebKitWebProcess etc) | 193 MB |
| **Total Trim** | **351 MB** |

Window-open target: 150 MiB. Not met. The WebKit window (trim-gui 128 + WebKit 193 = 321 MB) is the main cost, above the 150 target. trimd is 29 MB (over the 20 MiB target). The gap from the earlier 232 is because the window is now open on Overview with charts drawn and the WebKit process grew.

## Breakdown (2026-11-23, window open)

| process | PSS | role |
|---|---|---|
| WebKitNetworkProcess | 192 MB | WebKit network/storage process (main) |
| trim-gui (window) | 127 MB | the Trim window |
| trimd | 39 MB | the daemon |
| WebKitWebProcess | 34 MB | the page renderer |
| **Total** | **393 MB** | |

WebKitNetworkProcess is the largest single consumer (192 MB). The window and daemon are the other costs.

## Current (window open on Overview)
Total Trim memory: **0.45 GiB** (WebKitWebProcess 1625 + WebKitNetworkProcess 11 + trim-gui 110 + trimd 27). WebKit page renderer is the dominant cost.

## Egui spike (v4.2 Part 2, approved 2026-11-23)
- spike PSS: 34 MiB (trim-ui-spike, 0 min)
- under the 80 MiB threshold
- spike is minimal (Overview bar + app list, no graphs yet)

## Migration plan (approved)
Replace trim-gui WebKit window with the egui spike. Deliverables:
1. trim-gui runs the spike instead of the WebKit HTML window.
2. Spike gets the full Overview: sidebar (Overview, Profiles, Crash reports, Setup, Alerts, History), memory bar with palette, app list with actions (limit/freeze/more), activity feed, history charts.
3. One history chart (memory in use, 120s) with the crosshair rules.
4. Socket protocol: listen on trimd socket, subscribe to live samples.
5. Theme tokens, font, sentence case from v3.
6. Measure and report (docs/benchmarks.md, memory.md table).

## Phase 0 baseline (2026-11-24, WebKit app)
| process | PSS |
|---|---|
| trimd | 0 MiB |
| trim-gui | 68 MiB |
| WebKit (window+processes) | 140 MiB |
| **Total** | **209 MiB** |
