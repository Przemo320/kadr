#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod adb;
mod android;
mod app;
mod demo;
mod dialog;
mod draw;
mod editor;
mod export;
mod eyedropper;
mod history;
mod i18n;
mod project;
mod render;
#[cfg(test)]
mod tests;
mod updater;
mod widgets;
mod win_chrome;
mod workflow;
use eframe::egui;
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|s| matches!(s.as_str(), "export" | "texts" | "sample" | "--help"))
    {
        #[cfg(windows)]
        unsafe {
            extern "system" {
                fn AttachConsole(pid: u32) -> i32;
            }
            AttachConsole(u32::MAX);
        }
        if let Err(e) = i18n::cli(&args) {
            eprintln!("Kadr: {e}");
            std::process::exit(2)
        }
        return Ok(());
    }
    updater::cleanup_old_exe();
    let icon = demo::logo(128);
    let saved_ui = workflow::load_ui_state();
    let mut window = egui::ViewportBuilder::default()
        .with_inner_size(
            saved_ui
                .as_ref()
                .map(|s| [s.width, s.height])
                .unwrap_or([1390., 900.]),
        )
        .with_min_inner_size([960., 568.])
        .with_decorations(false)
        .with_icon(egui::IconData {
            rgba: icon.take(),
            width: 128,
            height: 128,
        });
    if let Some(ref s) = saved_ui {
        if let (Some(x), Some(y)) = (s.x, s.y) {
            if x >= -200.0 && y >= -200.0 && x < 8000.0 && y < 5000.0 {
                window = window.with_position([x, y]);
            }
        }
    }
    let opts = eframe::NativeOptions {
        viewport: window,
        centered: saved_ui.is_none(),
        ..Default::default()
    };
    eframe::run_native(
        "Kadr  •  Grafiki do Google Play",
        opts,
        Box::new(move |cc| {
            let mut studio = app::Studio::new_with_splash(&cc.egui_ctx);
            if let Some(name) = args.first().filter(|s| s.to_lowercase().ends_with(".kadr")) {
                studio.change(&cc.egui_ctx, app::Action::Open(Some(name.into())))
            }
            Ok(Box::new(studio))
        }),
    )
}
