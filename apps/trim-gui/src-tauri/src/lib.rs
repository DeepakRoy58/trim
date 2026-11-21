#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    let html = r#"<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"><title>trim</title>
<style>body{background:#0f1011;color:#f7f8f8;font-family:sans-serif;padding:40px;margin:0;}h1{color:#5e6ad2;font-size:48px;}</style>
</head>
<body><h1>trim</h1><p>trim is on</p></body>
</html>"#;
    let data_url = format!("data:text/html,{}", urlencoding::encode(html));
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_sample])
        .setup(move |app| {
            let win = tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(data_url.parse().unwrap()))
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
