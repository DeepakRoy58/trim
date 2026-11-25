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
