#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    tauri::Builder::default()
        .register_uri_scheme_protocol("trim", |_ctx, _request| {
            let html = include_str!("../../dist/index.html");
            tauri::http::Response::builder()
                .header("Content-Type", "text/html")
                .body(html.as_bytes().to_vec())
                .unwrap()
        })
        .invoke_handler(tauri::generate_handler![get_sample])
        .setup(|app| {
            let win = tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External("trim://localhost/index.html".parse().unwrap()))
                .title("trim")
                .inner_size(1100.0, 720.0)
                .build()?;
            let _ = win;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running trim");
}

#[tauri::command]
fn get_sample() -> String {
    let s = trim_core::sampler::sample();
    serde_json::to_string(&s).unwrap_or_default()
}
