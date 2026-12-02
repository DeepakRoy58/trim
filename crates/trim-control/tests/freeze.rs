#[test]
fn freeze_reclaim_measures_before_after() {
    // find the biggest app, measure pss, freeze+reclaim, measure after
    let s = trim_core::sampler::sample();
    let big = s
        .app_groups
        .iter()
        .filter(|g| !g.focused)
        .max_by_key(|g| g.pss_kb)
        .cloned()
        .unwrap();
    if big.name.is_empty() {
        println!("no app, skip");
        return;
    }
    let before = big.pss_kb;
    println!("app: {} before={}", big.name, before);
    std::env::set_var("TRIM_DRY_RUN", "0");
    let target = before as u64 * 60 / 100; // target 60% of current
    let r = trim_core::actions::freeze_reclaim(
        &big.group_id,
        &big.name,
        &big.members.iter().map(|m| m.pid).collect::<Vec<_>>(),
        target,
    );
    println!("freeze_reclaim result: {:?}", r);
    // measure after via sampler
    let s2 = trim_core::sampler::sample();
    if let Some(g) = s2.app_groups.iter().find(|g| g.group_id == big.group_id) {
        println!("after={}", g.pss_kb);
    }
    assert!(r.is_ok());
}
