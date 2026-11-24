#[test]
fn dry_run_limit_returns_without_cgroup() {
    std::env::set_var("TRIM_DRY_RUN", "1");
    let v = trim_control::limit("test-app", &[], 2 * 1024 * 1024 * 1024);
    assert_eq!(v.unwrap(), 2 * 1024 * 1024 * 1024);
}
