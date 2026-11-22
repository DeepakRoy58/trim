use eframe::egui;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn fetch_sample() -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let sock = format!("{}/trim.sock", runtime);
    let mut stream = UnixStream::connect(&sock).ok()?;
    stream.write_all(b"{\"cmd\":\"sample\"}\n").ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    serde_json::from_str(&buf).ok()
}

struct App {
    sample: Option<serde_json::Value>,
    last_fetch: std::time::Instant,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.last_fetch.elapsed().as_secs() >= 1 {
            self.sample = fetch_sample();
            self.last_fetch = std::time::Instant::now();
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        }
        let total_mem = self.sample.as_ref()
            .and_then(|s| s.get("memory")).and_then(|m| m.get("total_bytes")).and_then(|x| x.as_u64()).unwrap_or(1) as f64;
        let used_mem = self.sample.as_ref()
            .and_then(|s| s.get("memory")).and_then(|m| m.get("used_bytes")).and_then(|x| x.as_u64()).unwrap_or(0) as f64;

        ui.horizontal(|ui| {
            // sidebar
            ui.vertical(|ui| {
                ui.set_width(240.0);
                ui.label("Trim");
                for item in ["Overview", "Profiles", "Crash reports", "Setup"] {
                    let _ = ui.button(item);
                }
            });
            ui.separator();
            // main
            ui.vertical(|ui| {
                ui.heading(format!("{} of {} GiB in use", used_mem / 1e9, total_mem / 1e9));
                // memory bar
                let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                let frac = (used_mem / total_mem).clamp(0.0, 1.0) as f32;
                let filled = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * frac, rect.height()));
                painter.rect_filled(filled, 6.0, egui::Color32::from_rgb(120, 200, 160));
                // app list
                if let Some(s) = &self.sample {
                    if let Some(groups) = s.get("groups").and_then(|g| g.as_array()) {
                        for g in groups {
                            let name = g.get("name").and_then(|x| x.as_str()).unwrap_or("?");
                            let mem = g.get("memory_bytes").and_then(|x| x.as_u64()).unwrap_or(0);
                            ui.label(format!("{} - {} MiB", name, mem / 1024 / 1024));
                        }
                    }
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native("trim-ui-spike", options, Box::new(|_cc| {
        Ok(Box::new(App { sample: None, last_fetch: std::time::Instant::now() }))
    }))
}
