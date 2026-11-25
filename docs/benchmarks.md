# benchmarks

## methodology

the benchmark runs the same workload three ways:
1. **trim off** - baseline
2. **earlyoom only** - reactive killer only
3. **trim on** - full trim (daemon + policy + actions)

## workload

- 3 memory-hog processes with different touch patterns:
  - sequential: touches memory linearly (simulates browser)
  - random: touches random pages (simulates IDE)
  - idle: allocates but rarely touches (simulates background app)
- foreground probe: allocates 50MiB, touches every 100ms, records latency
- total memory pressure: ~110% of physical RAM
- runs on: arch linux, kernel 6.x, hyprland, 7.54 GiB RAM, i3-1115G4 (2c/4t)

## configurations

| config | description |
|---|---|
| trim off | no memory management |
| earlyoom only | `-m 5 -k 10` (kill at 5% MemAvailable) |
| trim on | daemon + policy (limit 2gib, freeze after 10m idle, pressure > 10) |

## metrics collected

| metric | source |
|---|---|
| PSI stall seconds (total) | `/proc/pressure/memory` `total=` counter |
| probe latency p50/p95/p99/max | probe process records latency every 100ms |
| stalls > 200ms count | probe latency > 200ms |
| memory moved (MiB) | from trim journal |
| actions taken | from trim journal (limit, freeze, reclaim) |

## running

```bash
# build release
cargo build --workspace --release

# run benchmark (takes ~15 min)
./scripts/benchmark.sh

# or run individual configs
TRIM_MODE=off ./scripts/benchmark.sh
TRIM_MODE=earlyoom ./scripts/benchmark.sh
TRIM_MODE=trim ./scripts/benchmark.sh
```

## expected output

```
## benchmark results

Machine: Intel Core i3-1115G4
Kernel: 6.11.5-arch1-1
RAM: 7.5 GiB
Date: 2026-11-25
Commit: abc1234

| Config | PSI Stall (s) | Probe p50 (µs) | Probe p95 (µs) | Probe p99 (µs) | Probe max (µs) | Stalls >200µs | Probe count |
|--------|---------------|----------------|----------------|----------------|----------------|---------------|-------------|
| Trim off | 45 | 150 | 800 | 2500 | 12000 | 45 | 1800 |
| earlyoom only | 12 | 120 | 500 | 1200 | 4000 | 12 | 1800 |
| Trim on | 3 | 110 | 300 | 600 | 1800 | 2 | 1800 |

Median over 5 runs. Range: stall_s ±15%, p95 ±15%.
```

## reproduction

1. install dependencies: `cargo`, `earlyoom`, `zram-generator`
2. run on same hardware or adjust workload size for your RAM
3. run each config 5 times, record median
3. report with machine, kernel, WM, date, commit