//! apply policy rules to running apps. every action is journaled and reversible.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use trim_core::actions;
use trim_core::fmt::human_size;
use trim_core::journal;
use trim_core::model::Sample;
use trim_policy::rules::{Action, Rule};

use crate::idle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Applied {
    pub kind: String,
    pub group_id: String,
    pub app: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuleState {
    pub applied: Vec<Applied>,
}

fn state_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(format!("{home}/.local/state/trim/rules-state.json"))
}

fn load_state() -> RuleState {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_state(state: &RuleState) {
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(state) {
        let _ = fs::write(path, json);
    }
}

/// the rule that matches the app currently holding the focus.
pub fn matching_rule<'a>(rules: &'a [Rule], focused: Option<&str>) -> Option<&'a Rule> {
    let focused = focused?.to_lowercase();
    rules.iter().find(|r| r.focus.to_lowercase() == focused)
}

fn find_group<'a>(sample: &'a Sample, name: &str) -> Option<&'a trim_core::model::AppGroup> {
    let want = name.to_lowercase();
    sample
        .app_groups
        .iter()
        .find(|g| g.name.to_lowercase() == want)
}

/// never touch the focused app, protected apps, or Trim itself.
fn safe_target(group: &trim_core::model::AppGroup) -> bool {
    !group.focused && !group.protected && !trim_core::protected::is_protected(&group.name)
}

fn action_kind(action: &Action) -> &'static str {
    match action {
        Action::Limit { .. } => "limit",
        Action::Freeze { .. } => "freeze",
    }
}

fn action_app(action: &Action) -> &str {
    match action {
        Action::Limit { app, .. } => app,
        Action::Freeze { app, .. } => app,
    }
}

/// apply the rule for the focused app. returns one sentence per action taken.
pub fn apply(rules: &[Rule], sample: &Sample) -> Vec<String> {
    let focused = sample
        .app_groups
        .iter()
        .find(|g| g.focused)
        .map(|g| g.name.clone());
    let Some(rule) = matching_rule(rules, focused.as_deref()) else {
        return Vec::new();
    };
    let mut state = load_state();
    let mut sentences = Vec::new();

    for action in &rule.actions {
        let Some(group) = find_group(sample, action_app(action)) else {
            continue;
        };
        if !safe_target(group) {
            continue;
        }
        match action {
            Action::Limit { bytes, .. } => {
                if group.cap_bytes == Some(*bytes) {
                    continue;
                }
                let prev = group.cap_bytes;
                match actions::limit(&group.group_id, &group.name, &group.pids, *bytes) {
                    Ok(_) => {
                        let sentence = format!(
                            "Capped {} at {} while {} was focused.",
                            group.name,
                            human_size(*bytes),
                            rule.focus
                        );
                        journal::record(
                            "rule-limit",
                            &group.name,
                            &group.group_id,
                            &sentence,
                            prev,
                        );
                        remember(&mut state, "limit", &group.group_id, &group.name);
                        sentences.push(sentence);
                    }
                    Err(e) => tracing::warn!("cannot cap {}: {e}", group.name),
                }
            }
            Action::Freeze { after, .. } => {
                if group.frozen {
                    continue;
                }
                if let Some(d) = after {
                    if idle::idle_seconds(&group.name) < d.seconds {
                        continue;
                    }
                }
                match actions::freeze(&group.group_id, &group.name, &group.pids) {
                    Ok(()) => {
                        let sentence = format!(
                            "Put {} on standby while {} was focused.",
                            group.name, rule.focus
                        );
                        journal::record(
                            "rule-freeze",
                            &group.name,
                            &group.group_id,
                            &sentence,
                            None,
                        );
                        remember(&mut state, "freeze", &group.group_id, &group.name);
                        sentences.push(sentence);
                    }
                    Err(e) => tracing::warn!("cannot freeze {}: {e}", group.name),
                }
            }
        }
    }
    save_state(&state);
    sentences
}

/// release rule actions that the current focus no longer asks for.
pub fn release_stale(rules: &[Rule], sample: &Sample) -> Vec<String> {
    let state = load_state();
    if state.applied.is_empty() {
        return Vec::new();
    }
    let focused = sample
        .app_groups
        .iter()
        .find(|g| g.focused)
        .map(|g| g.name.clone());
    let current = matching_rule(rules, focused.as_deref());
    let required: Vec<(String, String)> = current
        .map(|rule| {
            rule.actions
                .iter()
                .map(|a| (action_kind(a).to_string(), action_app(a).to_lowercase()))
                .collect()
        })
        .unwrap_or_default();

    let mut next = RuleState::default();
    let mut sentences = Vec::new();
    for applied in &state.applied {
        let still_wanted = required
            .iter()
            .any(|(kind, app)| kind == &applied.kind && app == &applied.app.to_lowercase());
        if still_wanted {
            next.applied.push(applied.clone());
            continue;
        }
        let outcome = match applied.kind.as_str() {
            "limit" => actions::remove_limit(&applied.group_id),
            "freeze" => actions::resume(&applied.group_id),
            _ => Ok(()),
        };
        match outcome {
            Ok(()) => {
                let sentence = format!(
                    "Released {} because the rule no longer applies.",
                    applied.app
                );
                journal::record("release", &applied.app, &applied.group_id, &sentence, None);
                sentences.push(sentence);
            }
            Err(e) => {
                tracing::warn!("cannot release {}: {e}", applied.app);
                next.applied.push(applied.clone());
            }
        }
    }
    save_state(&next);
    sentences
}

fn remember(state: &mut RuleState, kind: &str, group_id: &str, app: &str) {
    if state
        .applied
        .iter()
        .any(|a| a.kind == kind && a.group_id == group_id)
    {
        return;
    }
    state.applied.push(Applied {
        kind: kind.to_string(),
        group_id: group_id.to_string(),
        app: app.to_string(),
    });
}
