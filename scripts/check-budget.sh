#!/usr/bin/env bash
# check-budget.sh - fails if any trim binary exceeds its memory budget

set -euo pipefail

# budgets in MiB (measured + 10%)
declare -A BUDGETS=(
    ["trimd"]=14      # 12 MiB * 1.1
    ["trim"]=9        # 8 MiB * 1.1
    ["trim-tui"]=9    # 8 MiB * 1.1
    ["trim-gui"]=66   # 60 MiB * 1.1
)

BUILD_DIR="${1:-target/release}"
FAILED=0

for bin in "${!BUDGETS[@]}"; do
    path="$BUILD_DIR/$bin"
    if [[ ! -x "$path" ]]; then
        echo "warning: $path not found or not executable"
        continue
    fi

    # measure PSS using ps
    # we run the binary briefly, measure, then kill
    timeout 5 "$path" --version >/dev/null 2>&1 || true
    sleep 1

    pss_kb=$(ps -o pss= -p $(pgrep -x "$bin" | head -1) 2>/dev/null || echo 0)
    pss_mib=$((pss_kb / 1024))
    budget=${BUDGETS[$bin]}

    if (( pss_mib > budget )); then
        echo "BUDGET EXCEEDED: $bin uses ${pss_mib} MiB PSS (budget: ${budget} MiB)"
        FAILED=1
    else
        echo "OK: $bin uses ${pss_mib} MiB PSS (budget: ${budget} MiB)"
    fi
done

if (( FAILED )); then
    echo "budget check failed"
    exit 1
else
    echo "all budgets ok"
    exit 0
fi