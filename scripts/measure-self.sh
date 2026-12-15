#!/usr/bin/env bash
# samples trim processes every 5s: pss, rss, cpu%, wakeups
# states: daemon, tui, gui, gui-minimized, leak

set -euo pipefail

TRIM_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$TRIM_DIR"

state="${1:-daemon}"
dur="${2:-300}"
out="${3:-/tmp/measure-$(date +%s).csv}"

TRIMD="./target/debug/trimd"
TRIM_WINDOW="./target/debug/trim-window"
TRIM_CLI="./target/debug/trim"

cleanup() {
    pkill -f "trimd$" 2>/dev/null || true
    pkill -f "trim-window$" 2>/dev/null || true
    pkill -f "trim tui" 2>/dev/null || true
}
trap cleanup EXIT

get_trim_pids() {
    pgrep -f "^(trimd$|trim-window$|trim tui)" 2>/dev/null || true
}

get_pid_stats() {
    local pid=$1
    if [[ ! -f "/proc/$pid/status" ]]; then return; fi
    local name=$(cat "/proc/$pid/comm" 2>/dev/null)
    local pss=0 uss=0 rss=0 cpu=0 wakeups=0
    
    if [[ -f "/proc/$pid/smaps_rollup" ]]; then
        pss=$(awk '/^Pss:/ {print $2}' "/proc/$pid/smaps_rollup" 2>/dev/null || echo 0)
        uss=$(awk '/^Pss_Anon:/ {print $2}' "/proc/$pid/smaps_rollup" 2>/dev/null || echo 0)
        rss=$(awk '/^Rss:/ {print $2}' "/proc/$pid/smaps_rollup" 2>/dev/null || echo 0)
    fi
    
    if [[ -f "/proc/$pid/stat" ]]; then
        local utime=$(awk '{print $14}' "/proc/$pid/stat")
        local stime=$(awk '{print $15}' "/proc/$pid/stat")
        local starttime=$(awk '{print $22}' "/proc/$pid/stat")
        local now=$(awk '{print $1}' /proc/uptime)
        if [[ -n "$now" && "$starttime" -gt 0 ]]; then
            local total_time=$((utime + stime))
            local seconds=$((now - starttime / 100))
            if [[ $seconds -gt 0 ]]; then
                cpu=$(awk "BEGIN { printf \"%.1f\", ($total_time / 100.0) / $seconds * 100 }")
            fi
        fi
    fi
    
    if [[ -f "/proc/$pid/status" ]]; then
        wakeups=$(awk '/voluntary_ctxt_switches|nonvoluntary_ctxt_switches/ {sum += $2} END {print sum}' "/proc/$pid/status" 2>/dev/null || echo 0)
    fi
    
    echo "$pid $name ${pss:-0} ${uss:-0} ${rss:-0} ${cpu:-0} ${wakeups:-0}"
}

measure_loop() {
    local duration=$1
    local interval=5
    local iterations=$((duration / interval))
    
    echo "sampling every ${interval}s for ${duration}s (${iterations} samples)"
    echo "PID NAME PSS_KB USS_KB RSS_KB CPU% WAKEUPS"
    
    local i=0
    while [[ $i -lt $iterations ]]; do
        local pids=($(get_trim_pids))
        for pid in "${pids[@]}"; do
            local stats=$(get_pid_stats "$pid")
            if [[ -n "$stats" ]]; then
                echo "$stats"
            fi
        done
        echo "---"
        sleep $interval
        ((i++))
    done
}

case "${1:-daemon}" in
    daemon)
        echo "starting trimd..."
        ./target/debug/trimd >/tmp/trimd.log 2>&1 &
        sleep 2
        measure_loop 300
        ;;
    tui)
        echo "starting trimd + trim tui..."
        ./target/debug/trimd >/tmp/trimd.log 2>&1 &
        sleep 2
        ./target/debug/trim tui &
        sleep 2
        measure_loop 300
        ;;
    gui)
        echo "starting trimd + trim-window (overview)..."
        ./target/debug/trimd >/tmp/trimd.log 2>&1 &
        sleep 2
        ./target/debug/trim-window >/tmp/trim-window.log 2>&1 &
        sleep 5
        measure_loop 300
        ;;
    gui-minimized)
        echo "starting trimd + trim-window (minimized)..."
        ./target/debug/trimd >/tmp/trimd.log 2>&1 &
        sleep 2
        ./target/debug/trim-window >/tmp/trim-window.log 2>&1 &
        sleep 5
        hyprctl dispatch windowminimize class:trim-window 2>/dev/null || true
        measure_loop 300
        ;;
    leak)
        echo "30-minute leak check (daemon only)..."
        ./target/debug/trimd >/tmp/trimd.log 2>&1 &
        sleep 2
        measure_loop 1800
        ;;
    *)
        echo "usage: $0 {daemon|tui|gui|gui-minimized|leak} [duration] [output]"
        exit 1
        ;;
esac