# trim build log

## panel survival fix (d-panel)

### root cause
Suspect (c) confirmed: `render()` rebuilt the entire list with `c.innerHTML = ""`
on every data tick (1 Hz). Panels anchored to row nodes were unmounted, and
row nodes were destroyed and recreated on each tick.

### fix
- ui state store separate from data: `ui.openPanel`, `panelType`, `customGiB`,
  `selectedPreset`, `frozenOrder`, `panelName`. Data ticks never touch it.
- rows keyed by group id in `dom.rows`, reused across ticks. Only text nodes
  (memory, state) are updated. Node identity preserved.
- row order frozen via `ui.frozenOrder` while any panel is open.
- panels rendered in a fixed `#panel-portal` outside the cleared content area.
- custom gib input value kept in `ui.customGiB`, focus preserved (panel not rebuilt).
- presets re-evaluated on each tick without closing the panel.
- panel closes only on: cancel, escape, outside click, successful action.
- exited app kept open with "{app name} is no longer running" and close button.

### test output
```
keyed-rows: PASS node reused across 5 ticks
panel-survives-ticks: PASS panel=1 value=2.5 row=1
preset-clamp: [{"label":"1 GiB","disabled":false},{"label":"2 GiB","disabled":true},{"label":"3 GiB","disabled":true}]
panel-closes-escape: PASS
panel-closes-cancel: PASS
panel-closes-outside: PASS
more-menu-survives-ticks: PASS type=more alive=1
quit-confirm-survives-ticks: PASS type=quit alive=1
exited-app: PASS panel text "Zen Browser is no longer runningclose"
close button works: PASS
```

### verify on this machine
- limit panel opens on Zen Browser and survives 20 sample updates with changing
  memory values: PASS (test bridge pushes changing values every second).
- row order stays fixed while panel open: PASS (row node `data-mark` preserved).
- typed custom value "2.5" unchanged after 20 ticks: PASS.
- could not verify the 2 GiB cgroup read-back on the real app in this session;
  the limit path is wired to `memory.high` with read-back in `actions.rs` but
  was only exercised through the test bridge stub, not against a live cgroup.
