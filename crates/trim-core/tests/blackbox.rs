use trim_core::blackbox::{self, Sample};
#[test]
fn push_and_read_back() {
    let s = Sample { ts: 1, used_mb: 100, temp_c: 45.0, ..Default::default() };
    blackbox::push(s.clone());
    let v = blackbox::last(5);
    assert!(v.len() >= 1);
    assert_eq!(v[0].used_mb, 100);
}
#[test]
fn classify_returns_string() {
    let c = blackbox::classify();
    assert!(c.is_some());
}
#[test]
fn time_to_oom_none_when_not_growing() {
    let s = Sample { ts: 1, used_mb: 100, ..Default::default() };
    blackbox::push(s);
    // with 1 sample returns None
    assert!(blackbox::time_to_oom(7000).is_none());
}
