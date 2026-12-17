//! Colorazo desktop editor (BUILD_PLAN §9).
//!
//! `colorazo [image]`
#![cfg_attr(windows, windows_subsystem = "windows")]

mod ai;
mod app;
mod custom;
mod i18n;
mod left;
mod library;
mod local;
mod panel;
mod prefs;
mod render;
mod tools;

use std::path::PathBuf;

/// mimalloc keeps freed memory mapped, so the many full-size images a render makes are cheap to allocate.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> eframe::Result {
    let files: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    i18n::init("en");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Colorazo")
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_drag_and_drop(true),
        persist_window: false,
        persistence_path: eframe::storage_dir("Colorazo").map(|d| d.join("ui-state.ron")),
        ..Default::default()
    };
    eframe::run_native(
        "Colorazo",
        options,
        Box::new(move |cc| {
            add_symbol_font(&cc.egui_ctx);
            Ok(Box::new(app::ColorazoApp::new(cc, files)))
        }),
    )
}

/// The built-in fonts lack some icons (drag handle, reset arrow). Use the system's symbol font as a
/// fallback when it exists; without it those icons show as boxes.
fn add_symbol_font(ctx: &egui::Context) {
    let candidates = [
        "C:\\Windows\\Fonts\\seguisym.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Apple Symbols.ttf",
    ];
    let Some(bytes) = candidates.iter().find_map(|p| std::fs::read(p).ok()) else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "symbols".into(),
        std::sync::Arc::new(egui::FontData::from_owned(bytes)),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push("symbols".into());
    }
    ctx.set_fonts(fonts);
}
