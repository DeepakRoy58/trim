# security

## threat model

trim has two trust boundaries:

1. **trimd (daemon)** - runs as user, reads `/proc`, manages cgroups via systemd user manager
2. **trim-apply (privileged helper)** - runs as root via pkexec, performs allowlisted operations

## trim-apply threat model

trim-apply is the only component with elevated privileges. it accepts JSON plans on stdin with these allowlisted operations:

| operation | allowlist |
|---|---|
| `install_package` | `earlyoom`, `zram-generator`, `systemd-zram-generator` |
| `write_file` | `/etc/systemd/zram-generator.conf`, `/etc/sysctl.d/99-trim.conf` |
| `enable_service` / `disable_service` | `earlyoom.service`, `systemd-zram-generator.service`, `trim.service` |
| `set_sysctl` | `vm.swappiness`, `vm.vfs_cache_pressure`, `vm.dirty_ratio`, `vm.dirty_background_ratio` |

all other operations are rejected. file paths are validated against allowlist before write. packages are installed via distro package manager (pacman/apt/dnf/zypper), never curl|sh.

## network

trim makes **no network connections**. no telemetry, no update checks, no crash reporting. CI will enforce this.

## cgroup safety

- only uses `memory.high` (soft limit), never `memory.max` (hard kill)
- `memory.low` protects focused app
- `cgroup.freeze` is reversible
- `memory.reclaim` moves pages to compressed swap
- never uses `memory.max` or `oom_score_adj` to kill

## reporting vulnerabilities

report privately via GitHub Security Advisories. we'll respond within 7 days and coordinate disclosure.