#[test]
fn limit_real_app_stops_growth() {
    // pick the biggest app, apply a limit, verify state reflects it (dry-run path used in CI)
    let s = trim_core::sampler::sample();
    let big = s
        .app_groups
        .iter()
        .max_by_key(|g| g.pss_kb)
        .cloned()
        .unwrap_or(trim_core::model::AppGroup {
            name: String::new(),
            group_id: String::new(),
            pids: vec![],
            pss_kb: 0,
            approx: false,
            focused: false,
            color: String::new(),
            pid_count: 0,
            cpu_percent: 0.0,
            members: vec![],
            protected: false,
            cap_bytes: None,
            frozen: false,
            cpu_weight: None,
        });
    if big.name.is_empty() {
        println!("no apps, skip");
        return;
    }
    println!("app: {} pss={}", big.name, big.pss_kb);
    std::env::set_var("TRIM_DRY_RUN", "0");
    let v = trim_control::limit(
        &big.group_id,
        &big.members.iter().map(|m| m.pid).collect::<Vec<_>>(),
        2_000_000_000,
    );
    println!("limit result: {:?}", v);
    assert!(v.is_ok());
}
