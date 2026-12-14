use std::sync::atomic::{AtomicU64, Ordering};
use trim_core::blackbox::{self, Sample};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn with_temp_home<F>(f: F)
where
    F: FnOnce(&std::path::Path),
{
    let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("trim-blackbox-test-{}-{}", std::process::id(), id));
    std::fs::create_dir_all(&dir).unwrap();
    let old_home = std::env::var("HOME").ok();
    std::env::set_var("HOME", &dir);
    f(&dir);
    match old_home {
        Some(h) => std::env::set_var("HOME", h),
        None => std::env::remove_var("HOME"),
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn push_and_read_back() {
    with_temp_home(|_| {
        let s = Sample {
            ts: 1,
            used_mb: 100,
            temp_c: 45.0,
            ..Default::default()
        };
        blackbox::push(s.clone());
        let v = blackbox::last(5);
        assert!(!v.is_empty());
        assert_eq!(v[0].used_mb, 100);
    });
}

#[test]
fn classify_returns_string() {
    with_temp_home(|_| {
        let c = blackbox::classify();
        assert!(c.is_some());
    });
}

#[test]
fn time_to_oom_none_when_not_growing() {
    with_temp_home(|_| {
        let s = Sample {
            ts: 1,
            used_mb: 100,
            ..Default::default()
        };
        blackbox::push(s);
        // with 1 sample returns None
        assert!(blackbox::time_to_oom(7000).is_none());
    });
}

#[test]
fn time_to_oom_none_when_memory_falls() {
    with_temp_home(|_| {
        for i in 0..5 {
            blackbox::push(Sample {
                ts: i * 10_000,
                used_mb: (2000 - i * 100) as u64,
                ..Default::default()
            });
        }
        assert!(blackbox::time_to_oom(7000).is_none());
    });
}
