#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod config;
mod storage;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([768.0, 512.0])
            .with_min_inner_size([665.0, 452.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap(),
            ),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "DeepSeek for Codex",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(&cc.egui_ctx)))),
    )
}
