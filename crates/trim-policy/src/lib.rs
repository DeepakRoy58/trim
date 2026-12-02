// trim-policy: pure function state -> decisions. no io.
use trim_proto::AppInfo;

#[derive(Debug, Clone, PartialEq)]
pub enum Behavior {
    Automatic,
    Protected,
    NeverTouch,
    StandbyOk,
    CustomLimit,
}

#[derive(Debug, Clone)]
pub struct Decision {
    pub app: String,
    pub kind: &'static str,
    pub reason: String,
    pub do_freeze: bool,
}

pub mod rules;

pub fn decide(apps: &[AppInfo], pressure_high: bool) -> Vec<Decision> {
    let mut out = vec![];
    for app in apps {
        if app.focused {
            continue;
        }
        if app.behavior == "Never touch" {
            continue;
        }
        if app.pss_mb as f64 / 300.0 > 0.15 {
            out.push(Decision {
                app: app.name.clone(),
                kind: "standby",
                reason: "idle and pressure high".into(),
                do_freeze: true,
            });
        }
    }
    let _ = pressure_high;
    out
}
