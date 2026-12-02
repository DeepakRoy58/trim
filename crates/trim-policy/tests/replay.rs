use trim_policy::decide;
use trim_proto::AppInfo;

fn app(name: &str, pss: u64, focused: bool) -> AppInfo {
    AppInfo {
        id: name.into(),
        name: name.into(),
        pss_mb: pss,
        focused,
        behavior: "Automatic".into(),
        ..Default::default()
    }
}

#[test]
fn skips_focused_and_never_touch() {
    let apps = vec![
        app("a", 500, true),
        app("b", 100, false),
        app("c", 50, false),
    ];
    let d = decide(&apps, true);
    assert!(d.iter().all(|x| x.app != "a"));
}

#[test]
fn protected_still_skips() {
    let mut a = app("a", 500, false);
    a.behavior = "Never touch".into();
    let d = decide(&[a], true);
    assert!(d.is_empty());
}
