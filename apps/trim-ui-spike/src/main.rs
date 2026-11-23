use eframe::egui;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn fetch(cmd: &str) -> Option<serde_json::Value> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let mut s = UnixStream::connect(format!("{runtime}/trim.sock")).ok()?;
    s.write_all(format!("{{\"cmd\":\"{cmd}\"}}\n").as_bytes()).ok()?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).ok()?;
    serde_json::from_str(buf.trim()).ok()
}
fn hex(h: &str) -> egui::Color32 {
    u32::from_str_radix(h.trim_start_matches('#'), 16).ok()
        .map(|v| egui::Color32::from_rgb((v >> 16 & 255) as u8, (v >> 8 & 255) as u8, (v & 255) as u8)).unwrap_or(egui::Color32::from_rgb(0x62, 0x66, 0x6d))
}
fn gib(kb: u64) -> String {
    let v = kb as f64 / 1_048_576.0;
    if v >= 10.0 { format!("{v:.1} GiB") } else if v >= 1.0 { format!("{v:.2} GiB") } else { format!("{:.0} MiB", v * 1024.0) }
}
struct App { sample: Option<serde_json::Value>, last: std::time::Instant, nav: usize }
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
        if self.last.elapsed().as_secs() >= 1 { self.sample = fetch("sample"); self.last = std::time::Instant::now(); ui.ctx().request_repaint_after(std::time::Duration::from_secs(1)); }
        egui::Panel::right("sidebar").show(ui, |ui| {
            ui.add_space(16.0);
            ui.label(egui::RichText::new("Trim").strong().size(15.0));
            ui.add_space(14.0);
            for (i, n) in ["Overview","Profiles","Crash reports","Setup","Alerts","History"].iter().enumerate() {
                if ui.selectable_label(self.nav == i, *n).clicked() { self.nav = i; }
            }
            ui.add_space(16.0);
            let trim_kb = self.sample.as_ref().and_then(|s| s["app_groups"].as_array()).map(|a| a.iter().filter(|g| g["name"].as_str().map(|n| n=="Trim").unwrap_or(false)).map(|g| g["pss_kb"].as_u64().unwrap_or(0)).sum()).unwrap_or(0);
            ui.label(egui::RichText::new(gib(trim_kb)).size(13.0).color(egui::Color32::from_rgb(0x6b,0x6b,0x70)));
        });
        let s = match &self.sample { Some(s) => s, None => { ui.label("Reading system..."); return; } };
        let total = s["mem"]["total_kb"].as_u64().unwrap_or(1);
        let avail = s["mem"]["available_kb"].as_u64().unwrap_or(total);
        let used = total.saturating_sub(avail);
        let groups = s["app_groups"].as_array().cloned().unwrap_or_default();
        let sysmem = s["sysmem_kb"].as_u64().unwrap_or(0);
        // memory bar
        ui.add_space(10.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let mut x = rect.min.x;
        let t = total as f32;
        let mut push = |w: f32, c: egui::Color32, name: &str, painter: &egui::Painter, x: &mut f32, hatch: bool| {
            if w <= 0.0 { return; }
            let r = egui::Rect::from_min_size(egui::pos2(*x, rect.min.y), egui::vec2(w, rect.height()));
            painter.rect_filled(r, 6.0, c);
            if hatch {
                for i in 0..40 {
                    let p0 = egui::pos2(r.min.x + i as f32 * 8.0, r.min.y);
                    painter.line_segment([p0, egui::pos2(p0.x + 4.0, r.bottom())], egui::Stroke::new(1.0, egui::Color32::from_rgb(0xe2, 0xe4, 0xe9)));
                }
            }
            if r.width() >= 96.0 {
                painter.text(r.center(), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(13.0), egui::Color32::from_rgb(0x0f, 0x10, 0x11));
            }
            *x += w;
        };
        if let Some(f) = groups.iter().find(|g| g["focused"].as_bool().unwrap_or(false)) {
            let kb = f["pss_kb"].as_u64().unwrap_or(0);
            push(rect.width() * kb as f32 / t, egui::Color32::WHITE, f["name"].as_str().unwrap_or(""), &painter, &mut x, false);
        }
        for g in groups.iter().filter(|g| !g["focused"].as_bool().unwrap_or(false)) {
            let kb = g["pss_kb"].as_u64().unwrap_or(0);
            push(rect.width() * kb as f32 / t, hex(g["color"].as_str().unwrap_or("#62af98")), g["name"].as_str().unwrap_or(""), &painter, &mut x, false);
        }
        push(rect.width() * sysmem as f32 / t, egui::Color32::from_rgb(0x4a, 0x4d, 0x53), "System", &painter, &mut x, false);
        push(rect.width() * avail as f32 / t, egui::Color32::TRANSPARENT, "", &painter, &mut x, true);
        // used label below the bar (real value from trimd)
        let _ = rect;
        ui.label(egui::RichText::new(gib(used)).strong().size(14.0));
        ui.add_space(4.0);
        // app list
        ui.add_space(16.0);
        for g in groups.iter().take(15) {
            let kb = g["pss_kb"].as_u64().unwrap_or(0);
            let c = hex(g["color"].as_str().unwrap_or("#62af98"));
            ui.horizontal(|ui| {
                ui.add_sized(egui::vec2(12.0, 40.0), egui::Label::new(egui::RichText::new("").background_color(c)));
                ui.label(egui::RichText::new(g["name"].as_str().unwrap_or("")).strong().size(14.0));
                ui.label(egui::RichText::new(gib(kb)).size(13.0).color(egui::Color32::from_rgb(0x62, 0x66, 0x6d)).monospace());
            });
        }
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native("trim-ui-spike", eframe::NativeOptions { renderer: eframe::Renderer::Glow, ..Default::default() }, Box::new(|_cc| Ok(Box::new(App { sample: None, last: std::time::Instant::now(), nav: 0 }))))
}
