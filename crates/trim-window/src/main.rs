// trim-window: native window binary.

use trim_window::theme;
use trim_window::App;

fn main() -> eframe::Result<()> {
    // dev hook for checking the responsive layout: TRIM_WINDOW_SIZE=700x600
    let size = std::env::var("TRIM_WINDOW_SIZE")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        })
        .unwrap_or([1180.0, 760.0]);
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Trim",
        options,
        Box::new(|cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(App::new(cc)))
        }),
    )
}
