//! The Colorazo window (BUILD_PLAN §9): menu bar, toolbar, image view with compare modes, right panel
//! (histogram and the Filters stack), bottom bar. Pixel work runs in the render worker (`render.rs`).
//!
//! Left panel (presets, filters list, Last Edits, history) since phase 6; local adjustments are phase 7,
//! saving and the PhotoCraft link phase 8.

use crate::custom::hsl_channel_of;
use crate::i18n::{tr, trf};
use crate::left::{
    self, LeftAction, LeftIn, LeftOut, LeftState, SavePresetDialog, SaveResult, Thumbs,
};
use crate::library::{safe_file_name, Library};
use crate::local::{self, ImageGeo};
use crate::panel::{self, PanelOut, PanelState, Tool};
use crate::prefs::Prefs;
use crate::render::{self, Display, Done, Histogram, Job, Source};
use crate::tools::{self, Geo};
use azo_ui::history::History;
use azo_ui::view::{self, CompareMode, Layers, View, ZoomPref};
use azo_ui::widgets::{paint_histogram, Edit};
use colorazo_core::render::crop;
use colorazo_core::space::enc3;
use colorazo_core::{ImageE, Region, Settings};
use crossbeam_channel::{Receiver, Sender};
use egui::{Color32, Key, Modifiers, TextureHandle, TextureOptions};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Idle time after the last change before the full-quality preview and 1:1 detail are rendered.
const IDLE: Duration = Duration::from_millis(250);
/// Largest region rendered at 1:1 for the detail view (pixels).
const MAX_TILE_PIXELS: u64 = 16_000_000;

/// A loaded image, or why it failed.
enum Loaded {
    Ok { name: String, image: Arc<ImageE> },
    Err(String),
}

/// The image being edited.
struct Doc {
    name: String,
    src: Arc<Source>,
    original_tex: TextureHandle,
    after_tex: Option<TextureHandle>,
    histogram: Option<Histogram>,
    /// 1:1 detail: (generation, region, after, before).
    tile: Option<(u64, Region, TextureHandle, TextureHandle)>,
    /// The small proxy in linear light: local adjustment overlays and range-mask picking.
    small_lin: Arc<azo_core::image::ImageF32>,
}

/// Screenshot mode for documentation and checks (`COLORAZO_SCREENSHOT=out.png`, optional
/// `COLORAZO_PRESET=014` (or a recipe) and `COLORAZO_SELECT=1`, the 0-based section whose on-image tools to show): opens the
/// image given on the command line, applies the preset, waits for the full preview, saves a screenshot of
/// the window and quits.
struct Demo {
    shot: PathBuf,
    preset: Option<String>,
    select: Option<usize>,
    /// 0 waiting for the image, 1 waiting for the preview, 2 screenshot asked for.
    stage: u8,
    frames: u32,
}

impl Demo {
    fn from_env() -> Option<Self> {
        let shot = std::env::var_os("COLORAZO_SCREENSHOT")?;
        Some(Self {
            shot: PathBuf::from(shot),
            preset: std::env::var("COLORAZO_PRESET").ok(),
            select: std::env::var("COLORAZO_SELECT")
                .ok()
                .and_then(|v| v.parse().ok()),
            stage: 0,
            frames: 0,
        })
    }
}

struct Toast {
    text: String,
    error: bool,
    until: Instant,
}

pub struct ColorazoApp {
    settings: Settings,
    history: History<Settings>,
    panel: PanelState,
    view: View,
    doc: Option<Doc>,
    next_image_id: u64,
    generation: u64,
    shown_generation: u64,
    last_render_ms: f64,
    /// The last preview was rendered on the small proxy; render the full one after `IDLE`.
    needs_full: bool,
    last_change: Instant,
    /// Settings shown while a menu entry is hovered.
    hover: Option<Settings>,
    tile_requested: Option<(u64, Region)>,
    last_view: (f32, egui::Vec2),
    view_changed_at: Instant,
    job_tx: Sender<Job>,
    done_rx: Receiver<Done>,
    load_tx: Sender<Loaded>,
    load_rx: Receiver<Loaded>,
    loading: bool,
    toasts: Vec<Toast>,
    demo: Option<Demo>,
    left: LeftState,
    library: Library,
    prefs: Prefs,
    thumbs: Thumbs,
    save_dialog: Option<SavePresetDialog>,
    /// Hover previews asked for by either panel this frame.
    frame_hover: Option<Settings>,
    /// AI masks: model downloads and the worker thread.
    ai: crate::ai::AiState,
    ctx: egui::Context,
}

impl ColorazoApp {
    pub fn new(cc: &eframe::CreationContext<'_>, files: Vec<PathBuf>) -> Self {
        let ctx = cc.egui_ctx.clone();
        let wake = ctx.clone();
        let (job_tx, done_rx) = render::spawn(move || wake.request_repaint());
        let (load_tx, load_rx) = crossbeam_channel::unbounded();
        let settings = Settings::default();
        let ai = {
            let c = ctx.clone();
            crate::ai::AiState::new(move || c.request_repaint())
        };
        let mut app = Self {
            history: History::new(tr("history.open"), settings.clone()),
            settings,
            panel: PanelState::default(),
            view: View::new(CompareMode::Single, ZoomPref::Fit),
            doc: None,
            next_image_id: 1,
            generation: 0,
            shown_generation: 0,
            last_render_ms: 0.0,
            needs_full: false,
            last_change: Instant::now(),
            hover: None,
            tile_requested: None,
            last_view: (0.0, egui::Vec2::ZERO),
            view_changed_at: Instant::now(),
            job_tx,
            done_rx,
            load_tx,
            load_rx,
            loading: false,
            toasts: Vec::new(),
            demo: Demo::from_env(),
            left: LeftState::default(),
            library: Library::load(),
            prefs: Prefs::load(),
            thumbs: Thumbs::default(),
            save_dialog: None,
            frame_hover: None,
            ai,
            ctx,
        };
        if let Some(f) = files.into_iter().next() {
            app.open_path(f);
        }
        app
    }

    fn toast(&mut self, text: impl Into<String>, error: bool) {
        self.toasts.push(Toast {
            text: text.into(),
            error,
            until: Instant::now() + Duration::from_secs(if error { 6 } else { 3 }),
        });
    }

    // ------------------------------------------------------------ images

    fn open_path(&mut self, path: PathBuf) {
        let tx = self.load_tx.clone();
        let wake = self.ctx.clone();
        self.loading = true;
        std::thread::spawn(move || {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let msg = match azo_io::load_with(&path, azo_io::Transfer::Encoded) {
                Ok(l) => Loaded::Ok {
                    name,
                    image: Arc::new(l.image),
                },
                Err(e) => Loaded::Err(format!("{name}: {e:#}")),
            };
            let _ = tx.send(msg);
            wake.request_repaint();
        });
    }

    fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter(
                tr("dialog.images"),
                &["jpg", "jpeg", "png", "tif", "tiff", "webp", "bmp"],
            )
            .pick_file()
        {
            self.open_path(p);
        }
    }

    fn set_image(&mut self, name: String, image: Arc<ImageE>) {
        // Until saving arrives (phase 8), Last Edits remembers the stack of each image that is replaced.
        self.record_last_edit();
        let src = Arc::new(Source::new(self.next_image_id, image));
        self.thumbs.reset(src.image_id);
        self.next_image_id += 1;
        let p = &src.proxy;
        let original_tex = self.ctx.load_texture(
            "original",
            Display::of(p).color_image(),
            TextureOptions::LINEAR,
        );
        self.view.reset_for(src.full.w, src.full.h);
        self.toast(trf("toast.opened", &[&name]), false);
        let small_lin = Arc::new(colorazo_core::space::to_linear(&src.small));
        self.panel.local.reset();
        self.doc = Some(Doc {
            small_lin,
            name,
            src,
            original_tex,
            after_tex: None,
            histogram: None,
            tile: None,
        });
        self.tile_requested = None;
        self.history = History::new(tr("history.open"), self.settings.clone());
        self.request_preview(false);
    }

    // ------------------------------------------------------------ previews

    /// Queues a preview of the current (or hovered) settings.
    fn request_preview(&mut self, small: bool) {
        let Some(doc) = &self.doc else { return };
        self.generation += 1;
        self.needs_full = small;
        let _ = self.job_tx.send(Job::Preview {
            generation: self.generation,
            src: doc.src.clone(),
            settings: self.hover.clone().unwrap_or_else(|| self.settings.clone()),
            small,
        });
    }

    /// Reacts to an edit from the panel or the on-image tools.
    fn edited(&mut self, e: Edit, label: &str) {
        if e.changed {
            self.settings.clamp();
            self.last_change = Instant::now();
            self.request_preview(e.dragging);
        }
        if e.committed {
            if !e.changed {
                // A drag ended: show the full-quality preview now.
                self.request_preview(false);
            }
            self.history.commit(label, &self.settings);
        }
    }

    /// Remembers the current stack in Last Edits (when it does something).
    fn record_last_edit(&mut self) {
        if self.doc.is_some() && !self.settings.stack.is_empty() && self.demo.is_none() {
            self.library.record_last_edit(&self.settings);
            self.save_library();
        }
    }

    fn save_library(&mut self) {
        if self.demo.is_some() {
            return; // screenshot mode never writes the user's files
        }
        if let Err(e) = self.library.save() {
            self.toast(trf("toast.save_failed", &[&format!("{e:#}")]), true);
        }
    }

    fn save_prefs(&mut self) {
        if self.demo.is_some() {
            return;
        }
        if let Err(e) = self.prefs.save() {
            self.toast(trf("toast.save_failed", &[&format!("{e:#}")]), true);
        }
    }

    /// Applies whole settings from the left panel (a preset, a filter with a look, a Last Edit) as one
    /// history step.
    fn apply(&mut self, label: &str, s: Settings) {
        self.settings = s;
        self.panel.tool = None;
        if self
            .panel
            .selected
            .is_some_and(|u| self.settings.find(u).is_none())
        {
            self.panel.selected = None;
        }
        self.edited(panel::clicked(), label);
    }

    /// Reacts to what the left panel asked for.
    fn left_out(&mut self, out: LeftOut) {
        if let Some(h) = out.hover {
            self.frame_hover = Some(h);
        }
        if let Some((label, s)) = out.apply {
            self.apply(&label, s);
        }
        if out.library_changed {
            self.save_library();
        }
        if out.prefs_changed {
            self.save_prefs();
        }
        for a in out.actions {
            self.left_action(a);
        }
    }

    fn left_action(&mut self, a: LeftAction) {
        match a {
            LeftAction::SavePreset => self.save_dialog = Some(SavePresetDialog::default()),
            LeftAction::Import => self.import_presets(),
            LeftAction::ExportAll(imported) => {
                let Some(dir) = rfd::FileDialog::new().pick_folder() else {
                    return;
                };
                match self.library.export_all(imported, &dir) {
                    Ok(n) => self.toast(trf("toast.exported_presets", &[&n]), false),
                    Err(e) => self.toast(format!("{e:#}"), true),
                }
            }
            LeftAction::ExportPreset(id) => {
                let Some(p) = self.library.user(&id) else {
                    return;
                };
                let Some(path) = rfd::FileDialog::new()
                    .add_filter(tr("dialog.presets"), &["json"])
                    .set_file_name(format!("{}.json", safe_file_name(&p.file.name)))
                    .save_file()
                else {
                    return;
                };
                match self.library.export(&id, &path) {
                    Ok(()) => self.toast(trf("toast.exported_presets", &[&1]), false),
                    Err(e) => self.toast(format!("{e:#}"), true),
                }
            }
            LeftAction::UpdatePreset(id) => {
                if self.library.update(&id, &self.settings) {
                    self.save_library();
                    self.toast(tr("toast.preset_updated"), false);
                }
            }
            LeftAction::SelectHistory(i) => {
                if let Some(s) = self.history.select(i) {
                    self.settings = s;
                    self.request_preview(false);
                }
            }
            LeftAction::RemoveLastEdit(i) => {
                self.library.remove_last_edit(i);
                self.save_library();
            }
        }
    }

    fn import_presets(&mut self) {
        let Some(paths) = rfd::FileDialog::new()
            .add_filter(tr("dialog.presets"), &["json"])
            .pick_files()
        else {
            return;
        };
        let (n, errors) = self.library.import(&paths);
        self.save_library();
        if n > 0 {
            self.left.category = "p:imported".into();
            self.toast(trf("toast.imported_presets", &[&n]), false);
        }
        for e in errors {
            self.toast(e, true);
        }
    }

    /// The Save Preset dialog, while open.
    fn save_preset_dialog(&mut self, ctx: &egui::Context) {
        let Some(d) = self.save_dialog.as_mut() else {
            return;
        };
        match d.show(ctx, &self.library) {
            SaveResult::Open => {}
            SaveResult::Cancel => self.save_dialog = None,
            SaveResult::Save {
                name,
                include_local,
            } => {
                self.save_dialog = None;
                match self
                    .library
                    .save_preset(&name, &self.settings, include_local)
                {
                    Ok(id) => {
                        self.left.current = Some(format!("u:{id}"));
                        self.left.category = "p:custom".into();
                        self.save_library();
                        self.toast(trf("toast.preset_saved", &[&name]), false);
                    }
                    Err(e) => self.toast(format!("{e:#}"), true),
                }
            }
        }
    }

    /// Sends the thumbnails the left panel asked for to the render worker.
    fn queue_thumbs(&mut self) {
        let wanted = std::mem::take(&mut self.thumbs.wanted);
        let Some(doc) = &self.doc else { return };
        for (key, h, settings) in wanted {
            self.thumbs.mark_queued(&key, h);
            let _ = self.job_tx.send(Job::Thumb {
                src: doc.src.clone(),
                key: Thumbs::job_key(&key, h),
                settings,
            });
        }
    }

    fn left_panel(&mut self, ui: &mut egui::Ui) {
        let input = LeftIn {
            settings: &self.settings,
            history: &self.history,
        };
        let out = left::show(
            ui,
            &mut self.left,
            &mut self.library,
            &mut self.prefs,
            &mut self.thumbs,
            &input,
        );
        self.left_out(out);
    }

    fn set_hover(&mut self, h: Option<Settings>) {
        if h != self.hover {
            self.hover = h;
            // Leaving the menu (`None`) renders the current settings again: the preview reverts.
            self.request_preview(false);
        }
    }

    fn undo(&mut self) {
        if let Some(s) = self.history.undo() {
            self.settings = s;
            self.request_preview(false);
        }
    }

    fn redo(&mut self) {
        if let Some(s) = self.history.redo() {
            self.settings = s;
            self.request_preview(false);
        }
    }

    fn handle_messages(&mut self) {
        while let Ok(m) = self.load_rx.try_recv() {
            self.loading = false;
            match m {
                Loaded::Ok { name, image } => self.set_image(name, image),
                Loaded::Err(e) => self.toast(trf("toast.open_failed", &[&e]), true),
            }
        }
        while let Ok(d) = self.done_rx.try_recv() {
            match d {
                Done::Preview {
                    generation,
                    image,
                    histogram,
                    small,
                    millis,
                } => {
                    if generation < self.shown_generation {
                        continue;
                    }
                    self.shown_generation = generation;
                    self.last_render_ms = millis;
                    if let Some(doc) = &mut self.doc {
                        let tex = self.ctx.load_texture(
                            "after",
                            image.color_image(),
                            TextureOptions::LINEAR,
                        );
                        doc.after_tex = Some(tex);
                        if !small {
                            doc.histogram = Some(histogram);
                        }
                    }
                }
                Done::Sample { target, value } => self.picked(target, value),
                Done::Thumb {
                    image_id,
                    key,
                    image,
                } => {
                    let tex =
                        self.ctx
                            .load_texture("thumb", image.color_image(), TextureOptions::LINEAR);
                    self.thumbs.done(image_id, &key, tex);
                }
                Done::Tile {
                    generation,
                    region,
                    after,
                } => {
                    let Some(doc) = &mut self.doc else { continue };
                    let before = Display::of(&crop(&doc.src.full, region));
                    let a =
                        self.ctx
                            .load_texture("tile", after.color_image(), TextureOptions::LINEAR);
                    let b = self.ctx.load_texture(
                        "tile_before",
                        before.color_image(),
                        TextureOptions::LINEAR,
                    );
                    doc.tile = Some((generation, region, a, b));
                }
            }
        }
    }

    /// A pipette sample arrived: store it in the filter's setting.
    fn picked(&mut self, (uid, key): (u32, &'static str), value: Vec<f32>) {
        let Some(f) = self.settings.find_mut(uid) else {
            return;
        };
        let kind = f.kind();
        let Value::Object(mut v) = f.params.to_value() else {
            return;
        };
        match key {
            // HSL: select the channel of the picked colour.
            "selected" if value.len() == 3 => {
                let rgb = enc3([value[0], value[1], value[2]]);
                v.insert(key.into(), json!(hsl_channel_of(rgb)));
            }
            _ => {
                v.insert(key.into(), json!(value));
                if kind == colorazo_core::FilterKind::RemoveCast {
                    v.insert("mode".into(), json!("picked"));
                }
            }
        }
        if let Ok(p) = kind.parse_params(Value::Object(v)) {
            f.params = p;
            f.look = None;
            let label = format!("{}: {}", kind.info().name, tr("history.picked"));
            self.edited(panel::clicked(), &label);
        }
    }

    /// Full-quality preview after a drag, and the 1:1 detail when zoomed in.
    fn schedule(&mut self, dragging: bool) {
        let Some(doc) = &self.doc else { return };
        let now = Instant::now();
        if self.needs_full && !dragging && now - self.last_change >= IDLE {
            self.request_preview(false);
            return;
        }
        if self.needs_full || self.hover.is_some() || self.shown_generation != self.generation {
            return;
        }
        let proxy_scale = doc.src.proxy.w as f32 / doc.src.full.w as f32;
        let region = self.view.visible_region();
        let detail = self.view.zoom > proxy_scale * 1.05
            && (region.w as u64 * region.h as u64) <= MAX_TILE_PIXELS
            && region.w > 0
            && region.h > 0;
        if detail
            && now - self.view_changed_at >= Duration::from_millis(150)
            && self.tile_requested != Some((self.generation, region))
        {
            self.tile_requested = Some((self.generation, region));
            let _ = self.job_tx.send(Job::Tile {
                generation: self.generation,
                src: doc.src.clone(),
                settings: self.settings.clone(),
                region,
            });
        }
    }

    // ------------------------------------------------------------ UI parts

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.text_edit_focused();
        let (open, undo, redo, esc) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND, Key::O),
                !typing && i.consume_key(Modifiers::COMMAND, Key::Z),
                !typing
                    && (i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
                        || i.consume_key(Modifiers::COMMAND, Key::Y)),
                i.key_pressed(Key::Escape),
            )
        });
        if open {
            self.open_dialog();
        }
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }
        if esc {
            self.panel.tool = None;
        }
        // Local adjustments of the focused filter: Delete, M, Ctrl+C / Ctrl+V, Esc.
        if !self.dialog_open() {
            if let Some(uid) = self.panel.local.filter {
                if let Some(f) = self.settings.find_mut(uid) {
                    let skip = self.prefs.skip_local_delete_confirm;
                    let e = local::keys(ctx, &mut f.locals, &mut self.panel.local, skip);
                    self.edited(e, tr("history.local"));
                }
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if let Some(p) = dropped.into_iter().next() {
            self.open_path(p);
        }
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(tr("menu.file"), |ui| {
                if ui.button(tr("menu.open")).clicked() {
                    ui.close();
                    self.open_dialog();
                }
                ui.separator();
                if ui.button(tr("left.menu.save")).clicked() {
                    ui.close();
                    self.save_dialog = Some(SavePresetDialog::default());
                }
                if ui.button(tr("left.menu.import")).clicked() {
                    ui.close();
                    self.import_presets();
                }
                ui.separator();
                if ui.button(tr("menu.quit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(tr("menu.edit"), |ui| {
                if ui
                    .add_enabled(self.history.can_undo(), egui::Button::new(tr("menu.undo")))
                    .clicked()
                {
                    self.undo();
                }
                if ui
                    .add_enabled(self.history.can_redo(), egui::Button::new(tr("menu.redo")))
                    .clicked()
                {
                    self.redo();
                }
            });
            ui.menu_button(tr("menu.view"), |ui| {
                for (m, k) in [
                    (CompareMode::Single, "view.single"),
                    (CompareMode::Split, "view.split"),
                    (CompareMode::Side, "view.side"),
                ] {
                    if ui.radio(self.view.compare == m, tr(k)).clicked() {
                        self.view.compare = m;
                    }
                }
                ui.separator();
                if ui.button(tr("zoom.fit")).clicked() {
                    self.view.set_fit();
                }
                if ui.button("100 %").clicked() {
                    self.view.set_percent(100.0);
                }
            });
        });
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button(format!("📂 {}", tr("menu.open"))).clicked() {
                self.open_dialog();
            }
            ui.separator();
            for (m, k) in [
                (CompareMode::Single, "view.single"),
                (CompareMode::Split, "view.split"),
                (CompareMode::Side, "view.side"),
            ] {
                if ui.selectable_label(self.view.compare == m, tr(k)).clicked() {
                    self.view.compare = m;
                }
            }
            ui.separator();
            if ui.button(tr("zoom.fit")).clicked() {
                self.view.set_fit();
            }
            if ui.button("1:1").clicked() {
                self.view.set_percent(100.0);
            }
            ui.separator();
            if ui
                .add_enabled(self.history.can_undo(), egui::Button::new("↶"))
                .on_hover_text(tr("menu.undo"))
                .clicked()
            {
                self.undo();
            }
            if ui
                .add_enabled(self.history.can_redo(), egui::Button::new("↷"))
                .on_hover_text(tr("menu.redo"))
                .clicked()
            {
                self.redo();
            }
        });
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if self.loading {
                ui.spinner();
                ui.label(tr("status.loading"));
            }
            if let Some(doc) = &self.doc {
                ui.label(format!(
                    "{}  ·  {} × {}",
                    doc.name, doc.src.full.w, doc.src.full.h
                ));
                ui.separator();
                ui.label(format!("{:.0} %", self.view.percent()));
                ui.separator();
                ui.label(trf(
                    "status.render",
                    &[&format!("{:.0}", self.last_render_ms)],
                ));
                ui.separator();
                ui.label(trf("status.filters", &[&self.settings.stack.len()]));
            }
        });
    }

    fn right_panel(&mut self, ui: &mut egui::Ui) {
        // Histogram (RGB by default, BUILD_PLAN §9).
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 90.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 3.0, Color32::from_gray(25));
        if let Some(h) = self.doc.as_ref().and_then(|d| d.histogram.as_ref()) {
            let p = ui.painter_at(rect);
            paint_histogram(
                &p,
                rect,
                &h.r,
                Color32::from_rgba_unmultiplied(230, 70, 70, 110),
            );
            paint_histogram(
                &p,
                rect,
                &h.g,
                Color32::from_rgba_unmultiplied(70, 200, 80, 110),
            );
            paint_histogram(
                &p,
                rect,
                &h.b,
                Color32::from_rgba_unmultiplied(80, 120, 240, 110),
            );
        }
        ui.add_space(4.0);
        ui.heading(tr("panel.filters"));
        let hist = self.doc.as_ref().and_then(|d| d.histogram.clone());
        let mut out = PanelOut::default();
        let save_h = 34.0;
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .max_height(ui.available_height() - save_h)
            .show(ui, |ui| {
                panel::filters(
                    ui,
                    &mut self.panel,
                    &mut self.settings,
                    hist.as_ref(),
                    &mut out,
                );
            });
        if out.hover.is_some() {
            self.frame_hover = out.hover;
        }
        let (e, label) = (out.edit, out.label);
        self.edited(e, &label);
        if let Some(uid) = out.import_mask {
            self.import_mask(uid);
        }
        if let Some(m) = out.ai_want {
            self.ai.want(m);
        }
        if out.ai_cancel {
            if let Some(d) = &self.ai.download {
                d.cancel();
            }
        }
        ui.separator();
        if ui
            .add_sized(
                [ui.available_width(), 24.0],
                egui::Button::new(tr("left.menu.save")),
            )
            .clicked()
        {
            self.save_dialog = Some(SavePresetDialog::default());
        }
    }

    fn image_view(&mut self, ui: &mut egui::Ui) {
        let quick = ui.input(|i| i.key_down(Key::Backslash)) && !ui.ctx().text_edit_focused();
        let out = match &self.doc {
            None => view::show(ui, &mut self.view, None),
            Some(doc) => {
                let tile = doc
                    .tile
                    .as_ref()
                    .filter(|t| t.0 == self.generation)
                    .map(|t| (&t.2, &t.3, t.1));
                let layers = Layers {
                    after: doc.after_tex.as_ref(),
                    before: &doc.original_tex,
                    tile,
                    overlay: None,
                    quick_before: quick,
                    bg: Color32::from_gray(40),
                    info: String::new(),
                };
                view::show(ui, &mut self.view, Some(layers))
            }
        };
        let key = (self.view.zoom, self.view.center);
        if key != self.last_view {
            self.last_view = key;
            self.view_changed_at = Instant::now();
        }
        // On-image tools over the "after" image.
        let Some(doc) = &self.doc else { return };
        let Some((clip, img_rect)) = out.after else {
            return;
        };
        let geo = Geo {
            rect: img_rect,
            w: doc.src.full.w as f32,
            h: doc.src.full.h as f32,
        };
        // Pipette: a circle of the picker radius under the pointer.
        if let Some(Tool::Picker { uid, .. }) = self.panel.tool {
            if let Some(p) = ui
                .ctx()
                .pointer_hover_pos()
                .filter(|p| img_rect.contains(*p))
            {
                let r = self.picker_radius(uid);
                ui.painter()
                    .circle_stroke(p, r, egui::Stroke::new(1.5, Color32::WHITE));
                ui.painter()
                    .circle_stroke(p, r + 1.5, egui::Stroke::new(1.0, Color32::BLACK));
            }
        }
        let t = tools::show(ui, &mut self.panel, &mut self.settings, geo, out.click);
        if let Some((Tool::Picker { uid, key, kind }, at)) = t.sample {
            if let Some(before) = self.settings.stack.iter().position(|f| f.uid == uid) {
                // Picker radius is in screen points; convert to full-resolution pixels.
                let radius = self.picker_radius(uid) * self.view.ppp / self.view.zoom.max(1e-3);
                let _ = self.job_tx.send(Job::Sample {
                    src: doc.src.clone(),
                    settings: self.settings.clone(),
                    before,
                    at,
                    radius,
                    kind,
                    target: (uid, key),
                });
            }
        }
        let label = t.label;
        self.edited(t.edit, &label);

        // Local adjustments of the focused filter (only its dots are shown, §7.3).
        if self.panel.tool.is_some() {
            return;
        }
        let Some(doc) = &self.doc else { return };
        let (small, id) = (doc.small_lin.clone(), doc.src.image_id);
        let lgeo = ImageGeo {
            image: img_rect,
            clip,
            full: [doc.src.full.w, doc.src.full.h],
        };
        let click = out
            .click
            .map(|p| [p.x / doc.src.full.w as f32, p.y / doc.src.full.h as f32]);
        let Some(f) = self
            .panel
            .local
            .filter
            .and_then(|u| self.settings.find_mut(u))
        else {
            return;
        };
        let e = local::on_image(
            ui,
            lgeo,
            f,
            &mut self.panel.local,
            click,
            Some((&small, id)),
        );
        self.edited(e, tr("history.local"));
    }

    /// "Import mask…": a grayscale picture becomes a local adjustment of filter `uid`.
    fn import_mask(&mut self, uid: u32) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(tr("dialog.images"), &["png", "tif", "tiff", "jpg", "jpeg"])
            .pick_file()
        else {
            return;
        };
        match azo_io::load(&path) {
            Ok(img) => {
                let mask = azo_core::local::mask::mask_from_image(&img.image);
                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let Some(f) = self.settings.find_mut(uid) else {
                    return;
                };
                let a = colorazo_core::stack::LocalAdj::new(
                    local::next_name(&f.locals, azo_core::settings::LocalTool::Imported),
                    azo_core::settings::LocalShape::Imported { name, mask },
                );
                f.locals.push(a);
                let i = f.locals.len() - 1;
                self.panel.local.focus(Some(uid));
                self.panel.local.selected = Some(i);
                self.panel.selected = Some(uid);
                self.edited(panel::clicked(), tr("history.local"));
            }
            Err(e) => self.toast(trf("toast.import_mask_failed", &[&format!("{e:#}")]), true),
        }
    }

    /// AI masks: take finished results, start the next one, keep the section's status current.
    fn ai_tick(&mut self) {
        if let Some((_, r)) = self.ai.poll_download() {
            match r {
                Ok(()) => self.toast(tr("ai.downloaded"), false),
                Err(e) => self.toast(trf("ai.download_failed", &[&e]), true),
            }
        }
        for d in self.ai.poll() {
            if let Some(e) = d.error() {
                let msg = trf("ai.failed", &[&e]);
                self.toast(msg, true);
                continue;
            }
            if self
                .doc
                .as_ref()
                .is_some_and(|doc| doc.src.image_id == d.image_id())
            {
                // Every History step holding the same clicks gets the mask too (undo keeps it).
                self.history.patch(|s| crate::ai::apply(s, &d));
                if crate::ai::apply(&mut self.settings, &d) {
                    self.request_preview(false);
                }
            }
        }
        if let Some(doc) = &self.doc {
            let (id, img) = (doc.src.image_id, doc.src.proxy.clone());
            if self.ai.fill_cached_depth(&mut self.settings, id) {
                let ai = &self.ai;
                self.history.patch(|s| ai.fill_cached_depth(s, id));
                self.request_preview(false);
            }
            self.ai.request(&self.settings, id, &img);
        }
        self.panel.local.ai = self.ai.status(&self.settings);
        if self.panel.local.ai.working || self.panel.local.ai.downloading.is_some() {
            self.ctx.request_repaint_after(Duration::from_millis(150));
        }
    }

    /// Is a question with buttons showing? Then the local adjustment keys pause.
    fn dialog_open(&self) -> bool {
        self.ai.ask.is_some()
            || self.panel.local.confirm_delete.is_some()
            || self.save_dialog.is_some()
            || self.left.dialog.is_some()
    }

    /// "Download an AI model?"
    fn ai_window(&mut self, ctx: &egui::Context) {
        let Some(m) = self.ai.ask else { return };
        let f = m.file();
        let tool = match m {
            crate::ai::Model::Segment => tr("ai.tool_segment"),
            crate::ai::Model::Depth => tr("ai.tool_depth"),
        };
        let text = trf(
            "ai.ask_text",
            &[
                &tool,
                &f.file,
                &format!("{:.0}", f.size as f64 / 1e6),
                &f.license,
                &self.ai.dir().display(),
            ],
        );
        let mut answer = None;
        let (enter, esc) = azo_ui::widgets::dialog_keys(ctx);
        egui::Window::new(tr("ai.ask_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(420.0);
                ui.label(text);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if azo_ui::widgets::default_button(ui, tr("ai.ask_yes"), enter) {
                        answer = Some(true);
                    }
                    if azo_ui::widgets::cancel_button(ui, tr("ai.ask_no"), esc) {
                        answer = Some(false);
                    }
                });
            });
        match answer {
            Some(true) => self.ai.start_download(m),
            Some(false) => self.ai.decline(m),
            None => {}
        }
    }

    /// The question before deleting a local adjustment of the focused filter.
    fn local_confirm(&mut self, ctx: &egui::Context) {
        let Some(f) = self
            .panel
            .local
            .filter
            .and_then(|u| self.settings.find_mut(u))
        else {
            self.panel.local.confirm_delete = None;
            return;
        };
        let (e, dont_ask) = local::confirm_window(ctx, &mut f.locals, &mut self.panel.local);
        if dont_ask {
            self.prefs.skip_local_delete_confirm = true;
            self.save_prefs();
        }
        self.edited(e, tr("history.local"));
    }

    /// The picker radius of filter `uid` (screen points).
    fn picker_radius(&self, uid: u32) -> f32 {
        self.settings
            .find(uid)
            .map(|f| {
                panel::num(
                    f.params
                        .to_value()
                        .as_object()
                        .unwrap_or(&Default::default()),
                    "picker_radius",
                )
            })
            .filter(|r| *r > 0.0)
            .unwrap_or(colorazo_core::settings::PICKER_RADIUS_RANGE.default)
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.toasts.retain(|t| t.until > now);
        if self.toasts.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::unique("toasts"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -40.0))
            .show(ctx, |ui| {
                for t in &self.toasts {
                    let fill = if t.error {
                        Color32::from_rgb(120, 30, 30)
                    } else {
                        Color32::from_gray(50)
                    };
                    egui::Frame::popup(ui.style()).fill(fill).show(ui, |ui| {
                        ui.label(&t.text);
                    });
                }
            });
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

impl ColorazoApp {
    fn demo_tick(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.demo.take() else {
            return;
        };
        ctx.request_repaint_after(Duration::from_millis(30));
        match d.stage {
            0 if self.doc.is_some() => {
                if let Some(q) = &d.preset {
                    // A preset number or name, or else a recipe such as `hsl(Blue Sky) + curves(01)`.
                    let built = match colorazo_core::presets::builtin::find(q) {
                        Some(p) => p.build().ok(),
                        None => colorazo_core::presets::builtin::parse_recipe(q).ok(),
                    };
                    if let Some(s) = built {
                        self.settings = s;
                        self.history.commit("Preset", &self.settings);
                        self.request_preview(false);
                    }
                }
                // Left panel: sections to fold (`COLORAZO_FOLD=categories,presets`) and a filter whose
                // looks to unfold (`COLORAZO_LOOKS=vignette`).
                if let Ok(fold) = std::env::var("COLORAZO_FOLD") {
                    for id in ["categories", "presets", "filters", "last_edits", "history"] {
                        if fold.split(',').any(|f| f.trim() == id) {
                            self.left.toggle(id);
                        }
                    }
                }
                if let Ok(id) = std::env::var("COLORAZO_LOOKS") {
                    self.left.looks_open = colorazo_core::FilterKind::ALL
                        .iter()
                        .copied()
                        .find(|k| k.id() == id);
                }
                if let Some(i) = d.select {
                    self.panel.selected = self.settings.stack.get(i).map(|f| f.uid);
                }
                // Control points on the selected filter (`COLORAZO_LOCAL=x,y,size,op;…`, positions as
                // fractions); the first one is selected.
                if let (Ok(spec), Some(uid)) =
                    (std::env::var("COLORAZO_LOCAL"), self.panel.selected)
                {
                    if let Some(f) = self.settings.find_mut(uid) {
                        for p in spec.split(';') {
                            let v: Vec<f32> =
                                p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            if v.len() == 4 {
                                let mut a = colorazo_core::stack::LocalAdj::new(
                                    local::next_name(
                                        &f.locals,
                                        azo_core::settings::LocalTool::Point,
                                    ),
                                    azo_core::settings::LocalShape::point([v[0], v[1]]),
                                );
                                if let azo_core::settings::LocalShape::Point { size, .. } =
                                    &mut a.shape
                                {
                                    *size = v[2];
                                }
                                a.values.opacity = v[3];
                                a.neutral = v[3] == 0.0;
                                f.locals.push(a);
                            }
                        }
                        self.panel.local.focus(Some(uid));
                        self.panel.local.selected = (!f.locals.is_empty()).then_some(0);
                        self.history.commit("Local", &self.settings);
                        self.request_preview(false);
                    }
                }
                d.stage = 1;
            }
            1 if self.shown_generation == self.generation
                && !self.needs_full
                && self.thumbs.idle() =>
            {
                d.frames += 1;
                // A few frames so the texture and layout settle.
                if d.frames > 5 {
                    let path = d.shot.clone();
                    let wake = ctx.clone();
                    let cb = egui::ScreenshotCallback::new(move |img| {
                        let mut out = ImageE::new(img.width() as u32, img.height() as u32);
                        for (o, c) in out.data.iter_mut().zip(img.pixels()) {
                            *o = [c.r(), c.g(), c.b()].map(|v| v as f32 / 255.0);
                        }
                        let opt = azo_io::SaveOptions {
                            bit_depth: 8,
                            transfer: azo_io::Transfer::Encoded,
                            ..Default::default()
                        };
                        if let Err(e) = azo_io::save(&path, &out, opt) {
                            eprintln!("screenshot: {e:#}");
                        }
                        wake.send_viewport_cmd(egui::ViewportCommand::Close);
                        wake.request_repaint();
                    });
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(cb));
                    d.stage = 2;
                }
            }
            _ => {}
        }
        self.demo = Some(d);
    }
}

/// True for file names the app can open.
#[allow(dead_code)]
pub fn is_image(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        ["jpg", "jpeg", "png", "tif", "tiff", "webp", "bmp"].contains(&e.to_lowercase().as_str())
    })
}

impl eframe::App for ColorazoApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.record_last_edit();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_messages();
        self.demo_tick(ctx);
        self.shortcuts(ctx);
        let dragging = ctx.input(|i| i.pointer.any_down());
        self.schedule(dragging);
        if self.needs_full || self.shown_generation != self.generation {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.panel.has_image = self.doc.is_some();
        // The selected filter section decides whose local adjustments are shown and edited.
        if self
            .panel
            .selected
            .is_some_and(|u| self.settings.find(u).is_none())
        {
            self.panel.selected = None;
        }
        self.panel.local.focus(self.panel.selected);
        self.ai_tick();
        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status")
            .exact_size(30.0)
            .show(ui, |ui| self.bottom_bar(ui));
        egui::Panel::left("left")
            .exact_size(300.0)
            .resizable(false)
            .show(ui, |ui| self.left_panel(ui));
        egui::Panel::right("right")
            .exact_size(360.0)
            .resizable(false)
            .show(ui, |ui| self.right_panel(ui));
        egui::CentralPanel::no_frame().show(ui, |ui| self.image_view(ui));
        // Leaving every hovered entry (`None`) renders the current settings again.
        let h = self.frame_hover.take();
        self.set_hover(h);
        let mut out = LeftOut::default();
        left::dialogs(&ctx, &mut self.left, &mut self.library, &mut out);
        self.left_out(out);
        self.save_preset_dialog(&ctx);
        self.ai_window(&ctx);
        self.local_confirm(&ctx);
        self.queue_thumbs();
        self.toasts(&ctx);
    }
}
