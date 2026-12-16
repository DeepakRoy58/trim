<div align="center">
  <img src="assets/icons/icon.png" alt="trim logo" width="128" height="128">

  <h1>Trim</h1>
  <p>trim shows which apps are eating your memory, never touches the one you are using, and lets you cap or freeze the rest, so a linux laptop with little memory stays smooth. automatic standby for idle apps is the next big piece.
 </p>
</div>

<h5 align="center">
  <a href="#why-i-built-this">why i built this</a> |
  <a href="#what-works-today">what works today</a> |
  <a href="#how-trim-decides">how trim decides</a> |
  <a href="#the-engineering-inside">the engineering inside</a> |
  <a href="#keeping-trim-small">keeping trim small</a> |
  <a href="#is-trim-safe">is trim safe</a> |
  <a href="#build-and-run">build it</a> |
  <a href="#contributing">contributing</a>
</h5>

```bash
curl -L -o Trim.AppImage https://github.com/DeepakRoy58/trim/releases/latest/download/Trim-x86_64.AppImage
```

## what it is
 
trim has two parts. a small background service (`trimd`) reads what your computer is doing: how much memory each app really uses, how long apps are waiting for memory, cpu load and temperature. a window shows it as one bar split by app, with a list underneath. from the list you can put a memory cap on an app, freeze it, and undo what you did.
 
it is built for old and low-memory laptops, the kind with 4 to 16 gib of ram and no fancy graphics card, where opening one heavy program next to a browser can freeze everything.
 
## why i built this
 
i use an old laptop. it is a lenovo 82h8 with an intel core i3-1115g4 (2 cores, 4 threads) and 7.54 gib of usable memory, made of two different 4 gib modules. i run arch linux with hyprland, because i wanted a smooth desktop, and that is also why many people pick arch, debian or kali.
 
smooth stopped being true when i opened something heavy. docker pushed the cpu to 100 percent. intellij idea could take the whole system down, and sometimes the laptop shut itself off. a browser with a hundred threads sat in the background through all of it.
 
my first idea was simple: when one app takes a huge amount of memory, the others should step aside, like giving each app its own slice of the machine. i went looking for the tool that does this. the parts already exist in linux: control groups, pressure counters, compressed swap, earlyoom. but each does one job. some just kill a program. others need configuration files. none of them protects the app you are in, acts before the freeze, explains what it did in plain words, and lets you undo it.
 
so i started building trim. i do not know yet what caused my shutdowns. it might be memory, it might be heat. one of the things trim is meant to record is exactly that, so the next shutdown leaves evidence.
 
i first built the window with web technology. it worked, but in btop i saw the web engine alone use 500 to 800 mib at times. for a tool whose whole point is saving memory, that was the wrong foundation. the window is now native rust.
 
## screenshots

<table align="center">
  <tr>
    <td align="center"><img src="assets/overview.png" alt="Trim overview" width="430"></td>
    <td align="center"><img src="assets/crashreports.png" alt="Trim crash reports" width="430"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>overview:</b> memory by app, the bar and the list</sub></td>
    <td align="center"><sub><b>crash reports:</b> what the black box recorded before a shutdown</sub></td>
  </tr>
</table>

## what works today
 
trim is an early alpha. this list is what i have seen working on my own laptop.
 
- daemon (`trimd`) reads memory pressure, groups processes, applies limits
- terminal ui (`trim`) shows memory bar, app list, plan card, stalls
- window (`trim-window`) shows memory bar, app table, timeline, crash reports, health
- `trim limit <app> <size>` caps an app with `memory.high`
- `trim freeze <app>` pauses it with `cgroup.freeze`
- `trim wake <app>` unfreezes it
- `trim undo` reverses the last action
- `trim run -- <cmd>` makes room before launching
- `trim wrap <desktop>` wraps an app to run through trim
- `trim events` streams json lines for scripts
- `trim pause` / `trim resume` pauses automatic actions
- `trim notify test` sends a test notification
 
## how trim decides
 
trim uses what the kernel already offers instead of guessing.
 
| question | what trim uses |
|---|---|
| is memory getting tight? | pressure stall information (psi): the kernel counts how long apps wait for memory. this is a better signal than "percent used" |
| who holds the memory? | pss from `/proc/{pid}/smaps_rollup`, which splits shared pages fairly, grouped into apps |
| which app is mine right now? | the focused window from the compositor (hyprland first) |
| limit an app | the cgroup v2 soft limit `memory.high` |
| make memory | `memory.reclaim` pushes an app's cold pages to compressed swap |
| pause an app | `cgroup.freeze` |
 
one thing worth knowing: freezing an app does not free its memory. it only stops it using the cpu. to get memory back, the pages have to be moved out, and compressed swap gives back only part of them, not all.
 
## the engineering inside
 
| topic | how it shows up in trim | status |
|---|---|---|
| operating systems: control groups v2 | soft limits, freezing and reclaim per app | in use |
| operating systems: pressure stall information | the stall counter and the pressure label on the overview | in use |
| memory management: rss against pss | fair per-app numbers, because browsers share pages between processes | in use |
| process management | building the process tree and grouping processes into apps | in use |
| systems programming in rust | the service, the command line and the window are all rust | in use |
| inter-process communication | the window and the service talk over a unix socket | in use |
| databases: sqlite | history and the undo journal | in use, history tiers planned |
| event driven design | sleeping until the kernel reports pressure, instead of polling | planned |
| control theory | hysteresis, so trim does not flap between acting and relaxing | planned |
| security | a privileged helper that only accepts an allowlist of operations, through polkit | planned |
| statistics | a time-until-out-of-memory estimate from the memory slope | planned | 
 
## where the numbers come from

Every number in this README has a source in the repository:

| claim | evidence |
|---|---|
| memory and CPU footprint | `docs/memory.md` and `docs/benchmarks.md`, measured with `scripts/measure-self.sh` |
| binary size budgets | enforced on every release build by the CI size budget job |
| the window uses about 46 MiB | 30 samples of PSS from `/proc/{pid}/smaps_rollup`, in `docs/benchmarks.md` |
| the kernel needs cgroup v2 and PSI | `docs/kernel-requirements.md`, checked by `trim doctor` and `check-cgroup.sh` |

## keeping trim small
 
a tool that saves memory must not waste it. this is what i am doing about trim's own footprint, and how far along each step is. i measure trim's own memory as pss summed over all of its processes, with the window closed and open, over five minutes. i will publish those numbers here after i have run the script on the laptop above. i am not putting a number in this readme that i have not measured.
 
## benchmarks
 
the question is whether trim helps, not only whether it is small. the test i am building runs the same workload three ways: with trim off, with earlyoom only, and with trim on. the workload is a set of background processes holding memory, sized to about 110 percent of ram, and a foreground probe that touches memory every 100 ms and records how long it waited.
 
what it will report:
- seconds the system spent stalled on memory, from the kernel's pressure counters
- the probe's wait time at the median, 95th and 99th percentile, and the worst case
- how many times the probe waited more than 200 ms
- how much memory was moved, and which actions trim took
 
each setup runs at least five times, and the table shows the median and the range, with the machine, kernel and commit. there are no results yet. when there are, they go here with the scripts to reproduce them, including the runs where trim did not help.
 
## is trim safe?
 
- trim does not close or kill any app on its own.
- it never touches the compositor, the audio server, trim itself, or the app in focus.
- a cap is a soft limit. the kernel reclaims memory from the app and the app keeps running.
- a cap can be removed.
- the privileged steps planned for setup (zram, earlyoom) will show you the exact change first and ask for your permission through polkit.
 
what it cannot protect against:
- a frozen app cannot receive anything. a chat app without a tray icon can miss a message while frozen. that is why automatic freezing, when it arrives, will skip apps with a tray icon, audio or open calls.
- a tight cap can make an app slow while it loads memory back.
- it needs a linux kernel with cgroup v2 and pressure stall information. some distributions do not delegate every controller to your user by default.
 
## privacy
 
trim does not need the network and is designed to make no network connections. there is no telemetry. a check in ci that enforces this is planned.
 
## compatibility
 
| system | status |
|---|---|
| arch linux with hyprland | tested on one laptop |
| other distributions and desktops | not tested. they may work. please tell me what you see |
 
## license
 
trim is licensed under the **blue oak model license 1.0.0**.
 
this license lets you use, modify, and share trim freely. it requires that you give others the same freedom, and it protects you from patent claims. it is short, readable, and designed for small tools like this one.
 
you can read the full text at <https://blueoakcouncil.org/license/1.0.0>.
 
## build and run

```bash
# build everything
cargo build --workspace --release
 
# run the daemon (usually as a systemd user service)
./target/release/trimd
 
# open the terminal ui
./target/release/trim
 
# open the window
./target/release/trim-window
 
# quick commands
./target/release/trim status
./target/release/trim apps
./target/release/trim limit firefox 2gib
./target/release/trim freeze chromium
./target/release/trim run -- firefox
./target/release/trim wrap /usr/share/applications/firefox.desktop
```
 
## contributing
 
see [contributing.md](contributing.md) for how to build, test, and send changes. every commit must be small, pass tests, and follow the commit message rules. the test suite includes replay tests against real traces so nothing breaks silently.
