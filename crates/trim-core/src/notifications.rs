// notifications: desktop notifications with actions over the session bus.
#![allow(clippy::too_many_arguments)] // the freedesktop Notify signature has 8 parameters
use std::collections::HashMap;

use zbus::zvariant::Value;

#[derive(Debug)]
pub struct Notification {
    pub app_name: String,
    pub replaces_id: u32,
    pub app_icon: String,
    pub summary: String,
    pub body: String,
    pub actions: Vec<(String, String)>,
    pub hints: HashMap<String, String>,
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
            hints: HashMap::new(),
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

#[zbus::proxy(
    interface = "org.freedesktop.Notifications",
    default_service = "org.freedesktop.Notifications",
    default_path = "/org/freedesktop/Notifications"
)]
trait Notifications {
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<&str>,
        hints: HashMap<&str, Value<'_>>,
        expire_timeout: i32,
    ) -> zbus::Result<u32>;

    fn close_notification(&self, id: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    fn action_invoked(&self, id: u32, action_key: String);

    #[zbus(signal)]
    fn notification_closed(&self, id: u32, reason: u32);
}

async fn proxy() -> Result<NotificationsProxy<'static>, String> {
    let conn = zbus::Connection::session()
        .await
        .map_err(|e| format!("no session bus: {e}"))?;
    NotificationsProxy::new(&conn)
        .await
        .map_err(|e| format!("no notification service: {e}"))
}

/// Show a notification and return its id.
pub async fn notify(notif: &Notification) -> Result<u32, String> {
    let proxy = proxy().await?;
    let actions: Vec<&str> = notif
        .actions
        .iter()
        .flat_map(|(key, label)| [key.as_str(), label.as_str()])
        .collect();
    let hints: HashMap<&str, Value<'_>> = HashMap::new();
    proxy
        .notify(
            &notif.app_name,
            notif.replaces_id,
            &notif.app_icon,
            &notif.summary,
            &notif.body,
            actions,
            hints,
            notif.timeout,
        )
        .await
        .map_err(|e| e.to_string())
}

pub async fn close(id: u32) -> Result<(), String> {
    let proxy = proxy().await?;
    proxy
        .close_notification(id)
        .await
        .map_err(|e| e.to_string())
}

/// Receive (notification id, action key) for every clicked action button.
pub async fn listen_actions(
    tx: tokio::sync::mpsc::UnboundedSender<(u32, String)>,
) -> Result<(), String> {
    let proxy = proxy().await?;
    let mut stream = proxy
        .receive_action_invoked()
        .await
        .map_err(|e| e.to_string())?;
    tokio::spawn(async move {
        use futures_util::StreamExt;
        while let Some(signal) = stream.next().await {
            if let Ok(args) = signal.args() {
                let _ = tx.send((args.id, args.action_key.clone()));
            }
        }
    });
    Ok(())
}

/// For callers that are not inside a tokio runtime (the CLI). Async callers
/// (the daemon) use the async functions directly.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(future)
}

/// Synchronous wrappers for callers outside async code.
pub fn notify_sync(notif: &Notification) -> Result<u32, String> {
    block_on(notify(notif))
}

pub fn notify_question(app: &str, body: &str) -> Result<u32, String> {
    let notif = Notification::new(&format!("Trim asks about {app}"), body)
        .with_actions(vec![
            ("freeze".into(), "Freeze it".into()),
            ("ignore".into(), "Not now".into()),
        ])
        .with_timeout(30000);
    notify_sync(&notif)
}

pub fn notify_action(app: &str, action: &str, detail: &str) -> Result<u32, String> {
    let notif = Notification::new(&format!("{action} {app}"), detail);
    notify_sync(&notif)
}

pub fn notify_info(title: &str, body: &str) -> Result<u32, String> {
    let notif = Notification::new(title, body);
    notify_sync(&notif)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_flat_pairs() {
        let notif =
            Notification::new("a", "b").with_actions(vec![("freeze".into(), "Freeze it".into())]);
        let flat: Vec<&str> = notif
            .actions
            .iter()
            .flat_map(|(k, l)| [k.as_str(), l.as_str()])
            .collect();
        assert_eq!(flat, vec!["freeze", "Freeze it"]);
    }
}
