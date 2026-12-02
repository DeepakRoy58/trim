use trim_core::blackbox::{self, Sample};

fn sample(ts: i64, used_mb: u64) -> Sample {
    Sample {
        ts,
        used_mb,
        ..Default::default()
    }
}

// one test because the blackbox path follows HOME and tests share a process.
#[test]
fn time_to_oom_uses_real_timestamps() {
    let dir = std::env::temp_dir().join(format!("trim-blackbox-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let old_home = std::env::var("HOME").ok();
    std::env::set_var("HOME", &dir);

    // 100 MiB every 10 seconds, so 5600 MiB left takes 560 seconds.
    for i in 0..5 {
        blackbox::push(sample(i * 10_000, (1000 + i * 100) as u64));
    }
    assert_eq!(blackbox::time_to_oom(7000), Some(560));

    // memory falling means no estimate.
    std::fs::remove_file(dir.join(".local/state/trim/blackbox.jsonl")).ok();
    for i in 0..5 {
        blackbox::push(sample(i * 10_000, (2000 - i * 100) as u64));
    }
    assert!(blackbox::time_to_oom(7000).is_none());

    match old_home {
        Some(h) => std::env::set_var("HOME", h),
        None => std::env::remove_var("HOME"),
    }
    std::fs::remove_dir_all(&dir).ok();
}
