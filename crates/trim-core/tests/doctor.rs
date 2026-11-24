#[test]
fn doctor_returns_checks() {
    let cs = trim_core::doctor::checks();
    assert!(!cs.is_empty());
    assert!(cs.iter().any(|c| c.name.contains("cgroup")));
}
