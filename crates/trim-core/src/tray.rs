// tray: a real StatusNotifierItem with a dbusmenu over the session bus.
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::OnceLock;

use zbus::zvariant::{OwnedObjectPath, Structure, Value};

pub const WATCHER: &str = "org.kde.StatusNotifierWatcher";
pub const WATCHER_PATH: &str = "/StatusNotifierWatcher";

#[derive(Debug, Clone)]
pub struct TrayItem {
    pub id: String,
    pub title: String,
    pub icon_name: String,
}

/// What the owner picked in the tray menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Open,
    Pause,
    Resume,
    Quit,
}

impl TrayItem {
    pub fn new() -> Self {
        Self {
            id: "trim".to_string(),
            title: "Trim".to_string(),
            icon_name: "trim".to_string(),
        }
    }

    pub fn menu(&self) -> [(i32, &'static str, TrayAction); 4] {
        [
            (1, "Open Trim", TrayAction::Open),
            (2, "Pause Trim (1 hour)", TrayAction::Pause),
            (3, "Resume Trim", TrayAction::Resume),
            (4, "Quit Trim", TrayAction::Quit),
        ]
    }
}

impl Default for TrayItem {
    fn default() -> Self {
        Self::new()
    }
}

// the connection has to outlive registration
static CONNECTION: OnceLock<zbus::Connection> = OnceLock::new();

struct Sni {
    tx: Sender<TrayAction>,
}

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Sni {
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "trim"
    }

    #[zbus(property)]
    fn title(&self) -> &str {
        "Trim"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        "trim"
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath {
        OwnedObjectPath::try_from("/MenuBar")
            .unwrap_or_else(|_| OwnedObjectPath::try_from("/").unwrap())
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        true
    }

    fn activate(&self, _x: i32, _y: i32) {
        let _ = self.tx.send(TrayAction::Open);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {}

    fn context_menu(&self, _x: i32, _y: i32) {}

    fn scroll(&self, _delta: i32, _orientation: &str) {}
}

struct Menu {
    tx: Sender<TrayAction>,
}

fn menu_action(id: i32) -> Option<TrayAction> {
    match id {
        1 => Some(TrayAction::Open),
        2 => Some(TrayAction::Pause),
        3 => Some(TrayAction::Resume),
        4 => Some(TrayAction::Quit),
        _ => None,
    }
}

fn menu_props(id: i32, label: &str) -> HashMap<String, Value<'static>> {
    let mut map = HashMap::new();
    map.insert("label".into(), Value::from(label.to_string()));
    map.insert("enabled".into(), Value::from(true));
    map.insert("visible".into(), Value::from(true));
    let _ = id;
    map
}

fn menu_node(id: i32, label: &str) -> Value<'static> {
    let children: Vec<Value<'static>> = Vec::new();
    Value::Structure(Structure::from((id, menu_props(id, label), children)))
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    fn get_layout(
        &self,
        _parent_id: u32,
        _recursion_depth: i32,
        _property_names: Vec<String>,
    ) -> (u32, Value<'static>) {
        let item = TrayItem::new();
        let children: Vec<Value<'static>> = item
            .menu()
            .iter()
            .map(|(id, label, _)| menu_node(*id, label))
            .collect();
        let root = Value::Structure(Structure::from((0i32, menu_props(0, ""), children)));
        (1, root)
    }

    fn get_group_properties(
        &self,
        _ids: Vec<i32>,
        _property_names: Vec<String>,
    ) -> Vec<(String, Value<'static>)> {
        Vec::new()
    }

    fn get_property(&self, _id: i32, _name: String) -> Value<'static> {
        Value::from("")
    }

    fn event(&self, id: i32, event_id: String, _data: Value<'_>, _timestamp: u32) {
        if event_id == "clicked" {
            if let Some(action) = menu_action(id) {
                let _ = self.tx.send(action);
            }
        }
    }

    fn event_group(&self, _events: Vec<(i32, String, Value<'_>, u32)>) {}

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Register the tray on the session bus. Actions are sent on the channel.
pub async fn register_tray(tx: Sender<TrayAction>) -> Result<(), String> {
    let conn = zbus::Connection::session()
        .await
        .map_err(|e| format!("no session bus: {e}"))?;
    conn.object_server()
        .at("/StatusNotifierItem", Sni { tx: tx.clone() })
        .await
        .map_err(|e| e.to_string())?;
    conn.object_server()
        .at("/MenuBar", Menu { tx })
        .await
        .map_err(|e| e.to_string())?;
    conn.call_method(
        Some(WATCHER),
        WATCHER_PATH,
        Some(WATCHER),
        "RegisterStatusNotifierItem",
        &("/StatusNotifierItem",),
    )
    .await
    .map_err(|e| format!("no status notifier watcher: {e}"))?;
    let _ = CONNECTION.set(conn);
    Ok(())
}

pub fn register_tray_sync(tx: Sender<TrayAction>) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    runtime.block_on(register_tray(tx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_item_default() {
        let item = TrayItem::new();
        assert_eq!(item.id, "trim");
        assert_eq!(item.menu().len(), 4);
    }

    #[test]
    fn menu_actions_map() {
        assert_eq!(menu_action(1), Some(TrayAction::Open));
        assert_eq!(menu_action(4), Some(TrayAction::Quit));
        assert_eq!(menu_action(9), None);
    }
}
