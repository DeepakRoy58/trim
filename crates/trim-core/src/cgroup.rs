// plan cgroup operations for systemd scopes. dry-run friendly.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Op {
    pub kind: String,
    pub target: String,
    pub value: String,
}

pub fn plan_limit(app: &str, mem_bytes: u64) -> Vec<Op> {
    vec![
        Op {
            kind: "scope".into(),
            target: app.into(),
            value: "create".into(),
        },
        Op {
            kind: "property".into(),
            target: app.into(),
            value: format!("MemoryMax={}", mem_bytes),
        },
    ]
}

pub fn plan_freeze(app: &str, freeze: bool) -> Op {
    Op {
        kind: "freeze".into(),
        target: app.into(),
        value: if freeze { "1" } else { "0" }.into(),
    }
}

pub fn plan_release(app: &str) -> Vec<Op> {
    vec![Op {
        kind: "release".into(),
        target: app.into(),
        value: "all".into(),
    }]
}
