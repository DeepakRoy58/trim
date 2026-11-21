#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_sample])
        .run(tauri::generate_context!())
        .expect("error while running trim");
}

#[tauri::command]
fn get_sample() -> String {
    let s = trim_core::sampler::sample();
    serde_json::to_string(&s).unwrap_or_default()
}
