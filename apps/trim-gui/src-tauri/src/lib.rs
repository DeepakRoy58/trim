#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    tauri::Builder::default()
        .register_uri_scheme_protocol("trim", |_ctx, request| {
            let html = r#"<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"><title>trim</title>
<style>body{background:#0f1011;color:#f7f8f8;font-family:sans-serif;padding:40px;margin:0;}h1{color:#5e6ad2;font-size:48px;}p{color:#8a8f98;}</style>
</head>
<body>
<h1>trim</h1>
<p id="status">loading...</p>
<script>
  async function refresh() {
    try {
      const r = await window.__TAURI_INTERNALS__.invoke('get_sample');
      const s = JSON.parse(r);
      document.getElementById('status').textContent =
        'ram: ' + ((s.mem.total_kb - s.mem.available_kb)/1024/1024).toFixed(2) +
        ' of ' + (s.mem.total_kb/1024/1024).toFixed(2) + ' gib';
    } catch(e) {
      document.getElementById('status').textContent = 'err: ' + e;
    }
  }
  refresh();
  setInterval(refresh, 2000);
</script>
</body>
</html>"#;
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
