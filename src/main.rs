#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod app;
mod demo;
mod dialog;
mod draw;
mod editor;
mod export;
mod eyedropper;
mod project;
mod render;
#[cfg(test)]
mod tests;
mod updater;
mod widgets;
mod win_chrome;
use eframe::egui;
fn main() -> eframe::Result {
    updater::cleanup_old_exe();
    let icon = demo::logo(128);
    let window = egui::ViewportBuilder::default()
        .with_inner_size([1390., 900.])
        .with_min_inner_size([960., 568.])
        .with_decorations(false)
        .with_icon(egui::IconData {
            rgba: icon.take(),
            width: 128,
            height: 128,
        });
    let opts = eframe::NativeOptions {
        viewport: window,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Kadr  •  Grafiki do Google Play",
        opts,
        Box::new(|cc| Ok(Box::new(app::Studio::new_with_splash(&cc.egui_ctx)))),
    )
}
