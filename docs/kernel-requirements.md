# kernel requirements for trim

verified on this machine: arch linux, kernel 6.11.5-arch1-1, hyprland, cgroup v2

## cgroup v2

- unified hierarchy: yes (`/sys/fs/cgroup/cgroup.controllers` exists)
- controllers available: `cpuset cpu io memory hugetlb pids rdma misc`
- controllers delegated to user slice: `cpu io memory pids`
- user slice path: `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service`
- user scope: `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/user.scope`
- app.slice under user scope: `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice`

## psi (pressure stall information)

- `/proc/pressure/memory` exists: yes
- `/proc/pressure/cpu` exists: yes
- `/proc/pressure/io` exists: yes
- user cgroup pressure files: `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/memory.pressure` (yes)
- some avg10, full avg10, total counters present: yes
- triggers on user cgroup pressure (epoll): works

## memory controller features

- memory.low: yes
- memory.high: yes
- memory.max: yes
- memory.reclaim: yes (kernel 6.11 >= 5.19)
- memory.swap.max: yes
- memory.oom_control: yes
- memory.numa_stat: yes

## cpu controller features

- cpu.weight: yes (default 100, range 1-10000)
- cpu.max: yes (quota/period)
- cpu.pressure: yes

## io controller features

- io.weight: yes (default 100, range 1-10000)
- io.max: yes
- io.pressure: yes

## thermal

- cpu package sensor: `/sys/class/thermal/thermal_zone0/temp` (x86_pkg_temp)
- coretemp: `/sys/class/hwmon/hwmon*/temp*_input` (multiple cores)
- acpitz: `/sys/class/thermal/thermal_zone*/temp` (fallback)

## zram

- zram device: `/dev/zram0`
- zram compression: lzo-rle
- zram size: 4 GiB (configured via zram-generator)
- zram stats: `/sys/block/zram0/mm_stat` (orig_data_size, compr_data_size, mem_used_total)
- compression ratio: ~3.3:1 (observed)

## swap

- swap partition: 13.5 GiB
- swap priority: zram higher than disk swap
- swappiness: 60 (default)

## memory stats

- MemTotal: 7730 MiB (7.55 GiB)
- MemAvailable: varies
- MemFree: varies
- Buffers/Cached: varies
- SReclaimable: varies

## processes

- /proc/PID/statm: yes
- /proc/PID/smaps_rollup: yes (kernel 5.11+)
- /proc/PID/cgroup: yes (shows cgroup v2 path)
- /proc/PID/stat: yes
- /proc/PID/io: yes (for disk activity)

## systemd

- user manager: systemd --user
- systemd-run --user --scope: works
- StartTransientUnit via D-Bus: works
- user slice delegation: configured in `/etc/systemd/system/user@.service.d/delegate.conf`

## hyprland

- socket2: `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock`
- activewindowv2 event: yes
- focus change debounce: 150 ms (app-side)

## verification commands

```bash
# cgroup v2
ls /sys/fs/cgroup/cgroup.controllers
cat /sys/fs/cgroup/user.slice/cgroup.subtree_control

# psi
cat /proc/pressure/memory
cat /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/memory.pressure

# memory controller
ls /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/

# zram
zramctl
cat /sys/block/zram0/mm_stat

# thermal
cat /sys/class/thermal/thermal_zone0/temp
cat /sys/class/hwmon/hwmon*/temp*_input 2>/dev/null | head -5

# systemd
systemd-analyze --user unit-paths
```

## notes

- all features required by trim are present on this kernel (6.11)
- minimum kernel for full trim: 5.19 (memory.reclaim)
- minimum for psi: 4.20 (some), 5.2 (full)
- cgroup v2 required (standard on modern systemd distros)
- systemd user slice must have `memory cpu pids` delegated (configured)
