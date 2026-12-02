// tray: system tray icon using StatusNotifierItem (KDE/SN spec)
// Stub implementation - full D-Bus implementation requires more zbus setup
use anyhow::Result;

const SN_WATCHER: &str = "org.kde.StatusNotifierWatcher";
const SN_PATH: &str = "/StatusNotifierWatcher";

#[derive(Debug, Clone)]
pub struct TrayItem {
    pub id: String,
    pub title: String,
    pub icon_name: String,
    pub menu: Vec<MenuItem>,
}

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub action: String, // "open", "pause", "resume", "quit"
}

impl TrayItem {
    pub fn new() -> Self {
        Self {
            id: "trim".to_string(),
            title: "Trim".to_string(),
            icon_name: "trim".to_string(),
            menu: vec![
                MenuItem {
                    id: "open".to_string(),
                    label: "Open Trim".to_string(),
                    enabled: true,
                    action: "open".to_string(),
                },
                MenuItem {
                    id: "pause".to_string(),
                    label: "Pause Trim (1 hour)".to_string(),
                    enabled: true,
                    action: "pause".to_string(),
                },
                MenuItem {
                    id: "quit".to_string(),
                    label: "Quit Trim".to_string(),
                    enabled: true,
                    action: "quit".to_string(),
                },
            ],
        }
    }
}

impl Default for TrayItem {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn register_tray(_item: &TrayItem) -> Result<(), String> {
    // Stub - full implementation requires D-Bus setup
    Ok(())
}

pub async fn unregister_tray(_id: &str) -> Result<(), String> {
    Ok(())
}

// Synchronous wrappers
pub fn register_tray_sync(_item: &TrayItem) -> Result<(), String> {
    Ok(())
}

pub fn unregister_tray_sync(_id: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_item_default() {
        let item = TrayItem::new();
        assert_eq!(item.id, "trim");
        assert_eq!(item.menu.len(), 3);
    }
}
