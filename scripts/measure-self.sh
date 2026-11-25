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
TRIM_GUI="./target/debug/trim-gui"
TRIM_CLI="./target/debug/trim"

cleanup() {
    pkill -f "trimd$" 2>/dev/null || true
    pkill -f "trim-gui$" 2>/dev/null || true
    pkill -f "trim tui" 2>/dev/null || true
}
trap cleanup EXIT

get_trim_pids() {
    pgrep -f "^(trimd$|trim-gui$|trim tui)" 2>/dev/null || true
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
