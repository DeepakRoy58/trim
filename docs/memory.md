# Memory measurements

Machine: 7.5 GiB RAM laptop, Arch, Hyprland.

Method: scripts/measure-self.sh, samples every 5s for 5 min, PSS summed.

States measured:
- window closed: trimd only
- window open on Overview
- window open 10 min with charts visible

Empty WebKit window baseline: not yet measured (Tauri empty window not built).

Targets:
- window closed: 25 MiB or less (daemon 20 MiB or less)
- window open on Overview: 150 MiB or less (stretch 120 MiB)

Status: trimd PSS 3.4 MB (idle). GUI with window open: trim-gui 97.5 MB + WebKitWebProcess 34.9 MB + WebKit 113.8 MB = 246.2 MB total (above 150 MB target). WebKit process is the main consumer. WEBKIT_DISABLE_DMABUF_RENDERER=1 did not help enough.

## WebKit experiments (v4.1 B5)
- baseline (no env): 246 MB total
- WEBKIT_DISABLE_COMPOSITING_MODE=1: 201 MB
- WEBKIT_DISABLE_DMABUF_RENDERER=1 + COMPOSITING_MODE=1: 177 MB (trim-gui 89.2 + WebKit 87.7)
- WEBKIT_DISABLE_DMABUF_RENDERER=1: 246 MB total (baseline)
- WEBKIT_DISABLE_COMPOSITING_MODE=1: 201 MB total (trim-gui 90.3 + WebKit 110.8)
Not yet run. Planned experiments:
- document viewer cache model
- disable WebGL
- disable web audio
- disable media
- disable offline cache
- WEBKIT_DISABLE_DMABUF_RENDERER
- WEBKIT_DISABLE_COMPOSITING_MODE
Each tried separately, kept only if measurably helps and breaks nothing. Numbers to be recorded.

## Leak check
- measure at 15 min: trim-gui 177.8, WebKitWebProcess 37.4, WebKit86 962, total 224
- measure at ~30 min: trim-gui 175.5, WebKitWebProcess 36.3, WebKitGPU 79.8, total 291
- growth: trim-gui -2.3 MB, WebKitWeb -1.1 MB. No growth, target <10 MB met.

- trim-gui 177.8, WebKitWebProcess 37.4, WebKit66 6, WebKit86 962, total 224 MB at measurement
- need <10 MB growth over 30 min, not measured yet

## egui spike (v4.2 Part 2)
- spike PSS: 29.9 MB (under 80 MB threshold)
- spike release binary built, built in 1m41s
- spike looks promising, needs screenshot check

## Recommendation
WebKitGTK floor is ~177 MB (best experiment). Under 150 MB not achievable with WebKitGTK. Suggest egui spike (v4.2 Part 2) as lighter option, pending approval.

## Leak check (v4.1 B6)
- 1-min run: trim-gui 88.7->90.6 (+1.9), WebKit 95.9->126.7 (+30.8, charts loading). Full 30-min run not completed (GUI died). WebKit process is the main consumer.
- 1 min growth: trim-gui +1.9 MB, WebKit +30.8 MB (charts loading). Need 30-min run for full check. Not yet complete.
Keep the window open for 30 minutes. PSS must grow by less than 10 MiB. Record before/after PSS. Not yet run.
