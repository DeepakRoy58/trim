#!/usr/bin/env bash
# scripts/benchmark.sh
# benchmark harness: runs workload with trim off / earlyoom only / trim on
# prints markdown table with stall seconds, probe latency percentiles, etc.

set -euo pipefail

TRIM_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$TRIM_DIR"

BUILD_DIR="$TRIM_DIR/target/release"
TRIMD="$BUILD_DIR/trimd"
TRIM_CLI="$BUILD_DIR/trim"
EARLYOOM="/usr/bin/earlyoom"

# check dependencies
for cmd in cargo rustc; do
    if ! command -v $cmd >/dev/null; then
        echo "error: $cmd not found"
        exit 1
    fi
done

if [[ ! -x "$TRIMD" ]] || [[ ! -x "$TRIM_CLI" ]]; then
    echo "building release binaries..."
    cargo build --workspace --release
fi

# workload configuration
WORKLOAD_DIR="$TRIM_DIR/bench/workload"
mkdir -p "$WORKLOAD_DIR"

# build probe and hog
cat > "$WORKLOAD_DIR/Cargo.toml" <<'EOF'
[package]
name = "trim-bench"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "probe"
path = "probe.rs"

[[bin]]
name = "hog"
path = "hog.rs"

[dependencies]
ctrlc = "3"
EOF

cat > "$WORKLOAD_DIR/probe.rs" <<'EOF'
use std::time::{Duration, Instant};
use std::thread;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::env;

fn main() {
    let interval_ms = env::args().nth(1).unwrap_or("100".to_string()).parse::<u64>().unwrap();
    let size_mb = env::args().nth(2).unwrap_or("50".to_string()).parse::<usize>().unwrap();
    let duration_sec = env::args().nth(3).unwrap_or("300".to_string()).parse::<u64>().unwrap();
    
    let size_bytes = size_mb * 1024 * 1024;
    let mut buffer = vec![0u8; size_bytes];
    
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || r.store(false, Ordering::Relaxed)).unwrap();
    
    let mut latencies = Vec::new();
    let start = Instant::now();
    let duration = Duration::from_secs(duration_sec);
    let interval = Duration::from_millis(interval_ms);
    
    while running.load(Ordering::Relaxed) && start.elapsed() < duration {
        let iter_start = Instant::now();
        
        for chunk in buffer.chunks_mut(4096) {
            chunk[0] = chunk[0].wrapping_add(1);
        }
        
        let latency = iter_start.elapsed();
        latencies.push(latency.as_micros() as u64);
        
        let elapsed = start.elapsed();
        if elapsed >= duration { break; }
        
        let sleep_time = interval.saturating_sub(latency);
        thread::sleep(sleep_time);
    }
    
    latencies.sort();
    let len = latencies.len();
    if len > 0 {
        println!("PROBE_RESULTS");
        println!("count: {}", len);
        println!("p50: {}", latencies[len * 50 / 100]);
        println!("p95: {}", latencies[len * 95 / 100]);
        println!("p99: {}", latencies[len * 99 / 100]);
        println!("max: {}", latencies[len - 1]);
        println!("stalls_over_200us: {}", latencies.iter().filter(|&&x| x > 200).count());
    }
}
EOF

cat > "$WORKLOAD_DIR/hog.rs" <<'EOF'
use std::time::Duration;
use std::thread;
use std::env;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    let size_mb = env::args().nth(1).unwrap_or("100".to_string()).parse::<usize>().unwrap();
    let pattern = env::args().nth(2).unwrap_or("sequential".to_string());
    let duration_sec = env::args().nth(3).unwrap_or("300".to_string()).parse::<u64>().unwrap();
    
    let size_bytes = size_mb * 1024 * 1024;
    let mut buffer = vec![0u8; size_bytes];
    
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || r.store(false, Ordering::Relaxed)).unwrap();
    
    let start = Instant::now();
    let duration = Duration::from_secs(duration_sec);
    
    while running.load(Ordering::Relaxed) && start.elapsed() < duration {
        match pattern.as_str() {
            "sequential" => {
                for chunk in buffer.chunks_mut(4096) {
                    chunk[0] = chunk[0].wrapping_add(1);
                }
            }
            "random" => {
                use std::collections::hash_map::DefaultHasher;
                use std::hash::{Hash, Hasher};
                let mut hasher = DefaultHasher::new();
                for (i, byte) in buffer.iter_mut().enumerate() {
                    i.hash(&mut hasher);
                    *byte = hasher.finish() as u8;
                }
            }
            "idle" => {}
            _ => {}
        }
        thread::sleep(Duration::from_millis(100));
    }
}
EOF

cargo build --release --manifest-path "$WORKLOAD_DIR/Cargo.toml" 2>&1 | tail -5

PROBE_BIN="$WORKLOAD_DIR/target/release/probe"
HOG_BIN="$WORKLOAD_DIR/target/release/hog"

# run one configuration
run_config() {
    local name=$1
    local trim_mode=$2
    
    echo "=== running $name ($trim_mode) ==="
    
    pkill -f "probe$" 2>/dev/null || true
    pkill -f "hog$" 2>/dev/null || true
    pkill -f "trimd$" 2>/dev/null || true
    pkill -f "earlyoom$" 2>/dev/null || true
    sleep 2
    
    local earlyoom_pid=""
    local trimd_pid=""
    local hog_pids=()
    
    "$HOG_BIN" 500 sequential 300 >/dev/null 2>&1 & hog_pids+=($!)
    "$HOG_BIN" 300 random 300 >/dev/null 2>&1 & hog_pids+=($!)
    "$HOG_BIN" 200 idle 300 >/dev/null 2>&1 & hog_pids+=($!)
    
    case $trim_mode in
        earlyoom)
            if [[ -x "$EARLYOOM" ]]; then
                "$EARLYOOM" -m 5 -k 10 >/dev/null 2>&1 &
                earlyoom_pid=$!
            fi
            ;;
        trim)
            "$TRIMD" >/tmp/trimd-bench.log 2>&1 &
            trimd_pid=$!
            sleep 2
            ;;
    esac
    
    sleep 5
    
    "$PROBE_BIN" 100 50 300 >"/tmp/probe-$name.log" 2>&1 &
    local probe_pid=$!
    
    wait $probe_pid
    local probe_output=$(cat "/tmp/probe-$name.log")
    
    local stall_s=$(awk '/^total / {print $2/1000000}' /proc/pressure/memory 2>/dev/null || echo 0)
    
    kill $probe_pid 2>/dev/null || true
    for pid in "${hog_pids[@]}"; do kill $pid 2>/dev/null || true; done
    [[ -n "$earlyoom_pid" ]] && kill $earlyoom_pid 2>/dev/null || true
    [[ -n "$trimd_pid" ]] && kill $trimd_pid 2>/dev/null || true
    sleep 2
    
    local p50=0 p95=0 p99=0 max=0 stalls=0 count=0
    if echo "$probe_output" | grep -q "PROBE_RESULTS"; then
        p50=$(echo "$probe_output" | awk '/^p50:/ {print $2}')
        p95=$(echo "$probe_output" | awk '/^p95:/ {print $2}')
        p99=$(echo "$probe_output" | awk '/^p99:/ {print $2}')
        max=$(echo "$probe_output" | awk '/^max:/ {print $2}')
        stalls=$(echo "$probe_output" | awk '/^stalls_over_200us:/ {print $2}')
        count=$(echo "$probe_output" | awk '/^count:/ {print $2}')
    fi
    
    echo "$name|$trim_mode|$stall_s|$p50|$p95|$p99|$max|$stalls|$count"
}

echo "starting benchmark..."
echo "configuration: 3 hogs (500MB seq + 300MB rand + 200MB idle), probe 100ms/50MB for 300s"
echo ""

results=()
results+=($(run_config "run1" "off"))
results+=($(run_config "run2" "earlyoom"))
results+=($(run_config "run3" "trim"))

echo ""
echo "## benchmark results"
echo ""
echo "Machine: $(cat /proc/cpuinfo | grep 'model name' | head -1 | cut -d: -f2 | xargs)"
echo "Kernel: $(uname -r)"
echo "RAM: $(free -h | awk '/Mem:/ {print $2}')"
echo "Date: $(date -Iseconds)"
echo "Commit: $(git rev-parse --short HEAD 2>/dev/null || echo 'unknown')"
echo ""
echo "| Config | PSI Stall (s) | Probe p50 (µs) | Probe p95 (µs) | Probe p99 (µs) | Probe max (µs) | Stalls >200µs | Probe count |"
echo "|--------|---------------|----------------|----------------|----------------|----------------|---------------|-------------|"
for r in "${results[@]}"; do
    IFS='|' read -r name mode stall p50 p95 p99 max stalls count <<< "$r"
    echo "| $mode | $stall | $p50 | $p95 | $p99 | $max | $stalls | $count |"
done

echo ""
echo "Run 5 times for median/range (not implemented yet - run script 5x manually)"
