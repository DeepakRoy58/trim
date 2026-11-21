use tauri::Emitter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    let html = r#"<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"><title>trim</title>
<style>body{background:#0f1011;color:#f7f8f8;font-family:sans-serif;padding:40px;margin:0;}h1{color:#5e6ad2;font-size:48px;}p{color:#8a8f98;}</style>
</head>
<body>
<h1>trim</h1>
<p id="status">waiting for data...</p>
<script>
  if (window.__TAURI_INTERNALS__) {
    window.__TAURI_INTERNALS__.listen('sample', (e) => {
      document.getElementById('status').textContent = 'ram: ' + JSON.stringify(e.payload).substring(0,60);
    });
  } else {
    document.getElementById('status').textContent = 'no tauri internals';
  }
</script>
</body>
</html>"#;
    let data_url = format!("data:text/html,{}", urlencoding::encode(html));
    tauri::Builder::default()
        .setup(move |app| {
            let app_handle = app.handle().clone();
            // emit sample every 2s
            std::thread::spawn(move || {
                loop {
                    let s = trim_core::sampler::sample();
                    let json = serde_json::to_string(&s).unwrap_or_default();
                    let _ = app_handle.emit("sample", json);
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
            });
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
