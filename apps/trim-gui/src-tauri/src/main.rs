#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    std::env::set_var("GDK_BACKEND", "x11");
    std::env::set_var("GDK_GL_DISABLE", "1");
    std::env::set_var("GSK_RENDERER", "cairo");
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    trim_gui_lib::run()
}
