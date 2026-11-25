# contributing

## build and test

```bash
# build everything
cargo build --workspace

# run all tests (unit + replay)
cargo test --workspace -- --test-threads=1

# run live tests (requires root/cgroups)
cargo test --workspace --features live -- --test-threads=1

# format
cargo fmt --all -- --check

# lint
cargo clippy --workspace -- -D warnings
```

## commit rules

- small, one logical change per commit
- 20-80 lines changed (split >150)
- staged by file name, pushed after each
- message: short, lowercase, present tense, <60 chars, no period
- banned words: comprehensive, robust, enhance, leverage, seamless, streamline, utilize, various, improvements
- no trailers
- never force push, squash or amend pushed commits

## adding a trace for replay tests

1. run `trimd --replay --record trace.json` under load
2. copy to `tests/traces/<name>.json`
3. add test in `crates/trim-policy/tests/replay.rs`

## adding a compositor backend

1. implement `trim_core::focus::FocusProvider` trait
2. add to `trim_core::focus::get_provider()`
3. update docs/architecture.md

## code style

- functions < 40 lines
- one concern per file
- comments explain why, not what
- no unused abstractions