#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    let html = r#"<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"><title>trim</title>
<style>body{background:#ff0000;color:#fff;font-family:sans-serif;padding:40px;margin:0;}h1{color:#ffff00;font-size:64px;}</style>
</head>
<body><h1>TRIM WORKS</h1><p>If you see red, rendering works.</p></body>
</html>"#;
    let data_url = format!("data:text/html,{}", urlencoding::encode(html));
    tauri::Builder::default()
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
