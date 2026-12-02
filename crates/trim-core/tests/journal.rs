use trim_core::journal::{self, Entry};

#[test]
fn records_and_reads_entries() {
    let dir = std::env::temp_dir().join(format!("trim-journal-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // the journal path follows HOME, so point HOME at a temp dir for this test.
    let old_home = std::env::var("HOME").ok();
    std::env::set_var("HOME", &dir);
    journal::record(
        "limit",
        "zen",
        "zen-1",
        "Capped Zen at 2GiB while idea is focused.",
        Some(0),
    );
    let entries: Vec<Entry> = journal::last(5);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].kind, "limit");
    assert_eq!(entries[0].app, "zen");
    match old_home {
        Some(h) => std::env::set_var("HOME", h),
        None => std::env::remove_var("HOME"),
    }
    std::fs::remove_dir_all(&dir).ok();
}
