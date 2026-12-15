# benchmarks

## what was measured

Machine: 7.5 GiB RAM laptop, 4 threads, Arch Linux, Hyprland. Date: 2026-12-15.
Release build, window open on Overview, daemon running, 30 samples one second
apart from `/proc/{pid}/smaps_rollup`.

| process | PSS min | PSS avg | PSS max | RSS |
|---|---|---|---|---|
| trimd | 1 MiB | 1 MiB | 1 MiB | 4 MiB |
| trim-window | 46 MiB | 46 MiB | 46 MiB | 96 MiB |

PSS is the honest number for shared libraries: pages mapped by several
processes are split between them. RSS counts them once per process, so the
window's RSS (mostly the GL driver and the shared font/theme libraries) looks
larger than its real cost.

## why trim is small

- the daemon is event driven and sleeps when nothing changes
- the window keeps a compact timeline history (a few numbers per sample),
  not copies of the full daemon samples
- icons are 16px textures loaded once and cached
- the release profile uses fat LTO, one codegen unit, size optimisation and
  stripped symbols

## targets

| component | target | measured |
|---|---|---|
| trimd | 12 MiB PSS | 1 MiB |
| trim (CLI) | 8 MiB | - |
| trim-window | 60 MiB PSS | 46 MiB |

## the memory-pressure benchmark

`scripts/benchmark.sh` runs a workload of memory hogs sized to about 110% of
RAM with a latency probe, three ways: trim off, earlyoom only, trim on, five
runs each. It prints raw results. Those numbers are not in this document yet -
only numbers a script actually produced belong here, and the three-way run has
not been done on this machine.
