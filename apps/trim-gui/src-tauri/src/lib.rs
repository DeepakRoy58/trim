#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            use tauri::tray::TrayIconBuilder;
            let _tray = TrayIconBuilder::new()
                .tooltip("trim")
                .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_sample, get_status])
        .run(tauri::generate_context!())
        .expect("error while running trim");
}

#[tauri::command]
fn get_sample() -> String {
    let s = trim_core::sampler::sample();
    serde_json::to_string(&s).unwrap_or_default()
}

#[tauri::command]
fn get_status() -> String {
    serde_json::json!({"ok":true,"name":"trim"}).to_string()
}
