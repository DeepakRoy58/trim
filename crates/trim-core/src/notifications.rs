// notifications: desktop notifications via zbus/freedesktop (stub implementation)
use anyhow::Result;

const NOTIFICATION_INTERFACE: &str = "org.freedesktop.Notifications";
const NOTIFICATION_PATH: &str = "/org/freedesktop/Notifications";

#[derive(Debug)]
pub struct Notification {
    pub app_name: String,
    pub replaces_id: u32,
    pub app_icon: String,
    pub summary: String,
    pub body: String,
    pub actions: Vec<(String, String)>,
    pub hints: std::collections::HashMap<String, String>,
    pub timeout: i32,
}

impl Notification {
    pub fn new(summary: &str, body: &str) -> Self {
        Self {
            app_name: "Trim".to_string(),
            replaces_id: 0,
            app_icon: "trim".to_string(),
            summary: summary.to_string(),
            body: body.to_string(),
            actions: vec![],
            hints: std::collections::HashMap::new(),
            timeout: 5000,
        }
    }

    pub fn with_actions(mut self, actions: Vec<(String, String)>) -> Self {
        self.actions = actions;
        self
    }

    pub fn with_timeout(mut self, ms: i32) -> Self {
        self.timeout = ms;
        self
    }
}

// Stub implementation - full D-Bus implementation requires more zbus setup
pub async fn send_notification(_notif: &Notification) -> Result<u32, String> {
    Ok(0)
}

// synchronous wrapper for non-async contexts
pub fn notify_sync(_notif: &Notification) -> Result<u32, String> {
    Ok(0)
}

pub fn notify_question(_app: &str, _body: &str) -> Result<u32, String> {
    Ok(0)
}

pub fn notify_action(_app: &str, _action: &str, _detail: &str) -> Result<u32, String> {
    Ok(0)
}

pub fn notify_info(_title: &str, _body: &str) -> Result<u32, String> {
    Ok(0)
}
