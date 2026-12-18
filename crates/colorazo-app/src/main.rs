//! Colorazo desktop editor (BUILD_PLAN §9–11).
//!
//! `colorazo [--linked] [image…]`
//!   --linked   started by colorazo-launch: PhotoCraft is linked, Apply sends results back.
//!   --tray     start minimised (a launcher starts the other azo apps this way).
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
mod tasks;
mod tools;
mod tray;

use std::path::PathBuf;

/// mimalloc keeps freed memory mapped, so the many full-size images a render makes are cheap to allocate.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> eframe::Result {
    let mut linked = false;
    let mut background = false;
    let mut files: Vec<PathBuf> = Vec::new();
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--linked" => linked = true,
            "--tray" => background = true,
            // Options of newer azo versions are not files.
            s if s.starts_with("--") => {}
            _ => files.push(PathBuf::from(a)),
        }
    }
    i18n::init("en");

    // Only one Colorazo: a second start hands its files to the running one, which comes to the front.
    // Screenshot mode (COLORAZO_SCREENSHOT) runs on its own.
    let (tx, rx) = crossbeam_channel::unbounded();
    let ctx_slot: std::sync::Arc<std::sync::OnceLock<egui::Context>> = Default::default();
    if std::env::var_os("COLORAZO_SCREENSHOT").is_none() {
        let wake = {
            let slot = ctx_slot.clone();
            move || {
                if let Some(c) = slot.get() {
                    c.request_repaint();
                }
            }
        };
        if !tasks::single_instance(tx.clone(), wake, &files) {
            return Ok(());
        }
    }
    // The PhotoCraft link lives in the folder shared by all azo apps.
    azo_link::config::migrate_to_shared(&azo_link::COLORAZO);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Colorazo")
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            // Started by the launcher next to PhotoCraft: use the whole screen.
            .with_maximized(linked && !background)
            .with_icon(egui::IconData {
                rgba: tray::icon_rgba(64),
                width: 64,
                height: 64,
            })
            .with_drag_and_drop(true),
        persist_window: false,
        persistence_path: eframe::storage_dir("Colorazo").map(|d| d.join("ui-state.ron")),
        ..Default::default()
    };
    eframe::run_native(
        "Colorazo",
        options,
        Box::new(move |cc| {
            let _ = ctx_slot.set(cc.egui_ctx.clone());
            add_symbol_font(&cc.egui_ctx);
            Ok(Box::new(app::ColorazoApp::new(
                cc,
                linked,
                background,
                files,
                (tx, rx),
            )))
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
