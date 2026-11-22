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

Status: not yet measured. Run scripts/measure-self.sh to populate.
