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
    
