//! The Colorazo window (BUILD_PLAN §9): menu bar, toolbar, image view with compare modes, right panel
//! (histogram and the Filters stack), bottom bar. Pixel work runs in the render worker (`render.rs`).
//!
//! Left panel (presets, filters list, Last Edits, history) since phase 6, local adjustments since phase 7.
//! Phase 8: several open images (a strip at the bottom of the view), Save / Save As / Save All, Quick
//! Export, "Save and edit later", the PhotoCraft link (fetch with Ctrl+Alt+C, Apply sends the result back
//! as a layer), the clipboard, and the notification-area icon. Slow work runs in `tasks.rs`.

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
use crate::tasks::{self, LoadedImage, Msg, Origin};
use crate::tools::{self, Geo};
use azo_ui::history::History;
use azo_ui::view::{self, CompareMode, Layers, View, ZoomMode, ZoomPref};
use azo_ui::widgets::{paint_histogram, Edit};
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
/// The same limit in the full-screen preview, where the sharp render may take a moment longer.
const MAX_TILE_PIXELS_FULLSCREEN: u64 = 64_000_000;

/// The image being edited.
struct Doc {
    name: String,
    src: Arc<Source>,
    /// Where the image came from (a file, PhotoCraft, the clipboard).
    origin: Origin,
    /// 8 or 16: the depth Save writes.
    bit_depth: u8,
    /// ICC profile and EXIF of the opened file, written into saved files.
    meta: Arc<azo_io::Metadata>,
    /// Where Save writes without asking, once the image was saved somewhere else.
    save_path: Option<PathBuf>,
    original_tex: TextureHandle,
    after_tex: Option<TextureHandle>,
    histogram: Option<Histogram>,
    /// 1:1 detail: (generation, region, after, before).
    tile: Option<(u64, Region, TextureHandle, TextureHandle)>,
    /// The small proxy in linear light: local adjustment overlays and range-mask picking.
    small_lin: Arc<azo_core::image::ImageF32>,
}

/// An open image that is not the active one (in the strip at the bottom of the view).
struct Parked {
    doc: Doc,
    settings: Settings,
    history: History<Settings>,
    local: crate::local::LocalUi,
    edit_later: bool,
}

/// Screenshot mode for documentation and checks (`COLORAZO_SCREENSHOT=out.png`, optional
/// `COLORAZO_PRESET=014` (or a recipe) and `COLORAZO_SELECT=1`, the 0-based section whose on-image tools to show): opens the
/// image given on the command line, applies the preset, waits for the full preview, saves a screenshot of
/// the window and quits. `COLORAZO_FULLSCREEN=1` shows the full-screen preview. Several images on the command line all open (the strip shows them); the
/// screenshot waits until every one has arrived.
struct Demo {
    shot: PathBuf,
    /// Images given on the command line.
    files: usize,
    preset: Option<String>,
    select: Option<usize>,
    /// 0 waiting for the image, 1 waiting for the preview, 2 screenshot asked for.
    stage: u8,
    frames: u32,
}

impl Demo {
    fn from_env(files: usize) -> Option<Self> {
        let shot = std::env::var_os("COLORAZO_SCREENSHOT")?;
        Some(Self {
            shot: PathBuf::from(shot),
            files,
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

/// Compare mode and zoom (mode, value, centre) of the editor while the full-screen preview shows.
struct EditorView {
    compare: CompareMode,
    mode: ZoomMode,
    zoom: f32,
    center: egui::Vec2,
}

pub struct ColorazoApp {
    settings: Settings,
    history: History<Settings>,
    panel: PanelState,
    view: View,
    /// Full-screen preview: only the finished photo. Holds the view to go back to.
    fullscreen: Option<EditorView>,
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
    msg_tx: Sender<Msg>,
    msg_rx: Receiver<Msg>,
    /// A task is running (opening, saving, PhotoCraft): its label.
    busy: Option<String>,
    /// The other open images in strip order, without the active one, which sits at `active_slot`.
    others: Vec<Parked>,
    active_slot: usize,
    /// "Save and edit later" is ticked for the active image.
    edit_later: bool,
    /// An edit-later TIFF was opened; asking whether to continue editing it.
    later_prompt: Option<Box<LoadedImage>>,
    /// Started by `colorazo-launch`: PhotoCraft is linked.
    linked: bool,
    /// Notification-area icon, while "keep running in the notification area" is on.
    tray: Option<crate::tray::Tray>,
    /// Quit was chosen in the tray menu: let the window close for real.
    quitting: bool,
    /// Started with `--tray` by a launcher: go to the background after the first frame.
    start_in_background: bool,
    /// Help › About is open.
    about: bool,
    _hotkey: Option<global_hotkey::GlobalHotKeyManager>,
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
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        linked: bool,
        background: bool,
        files: Vec<PathBuf>,
        (msg_tx, msg_rx): (Sender<Msg>, Receiver<Msg>),
    ) -> Self {
        let ctx = cc.egui_ctx.clone();
        let wake = ctx.clone();
        let (job_tx, done_rx) = render::spawn(move || wake.request_repaint());
        let mut toasts = Vec::new();
        let hotkey = {
            let c = ctx.clone();
            match tasks::register_hotkey(msg_tx.clone(), move || c.request_repaint()) {
                Ok(m) => Some(m),
                Err(e) => {
                    toasts.push(Toast {
                        text: trf("toast.hotkey_unavailable", &[&format!("{e:#}")]),
                        error: true,
                        until: Instant::now() + Duration::from_secs(6),
                    });
                    None
                }
            }
        };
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
            fullscreen: None,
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
            msg_tx,
            msg_rx,
            busy: None,
            others: Vec::new(),
            active_slot: 0,
            edit_later: false,
            later_prompt: None,
            linked,
            tray: None,
            quitting: false,
            start_in_background: background,
            about: false,
            _hotkey: hotkey,
            toasts,
            demo: Demo::from_env(files.len()),
            left: LeftState::default(),
            library: Library::load(),
            prefs: Prefs::load(),
            thumbs: Thumbs::default(),
            save_dialog: None,
            frame_hover: None,
            ai,
            ctx,
        };
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(h) = cc.window_handle() {
                if let RawWindowHandle::Win32(w) = h.as_raw() {
                    crate::tray::set_window(w.hwnd.get());
                }
            }
        }
        if app.demo.is_none() {
            app.sync_tray();
        }
        app.open_paths(files);
        app
    }

    /// Starts or ends the full-screen preview: the finished photo alone on black, fitted to the screen.
    /// Ending it restores the compare mode and the zoom.
    fn set_fullscreen(&mut self, on: bool) {
        if on == self.fullscreen.is_some() || (on && self.doc.is_none()) {
            return;
        }
        if on {
            self.fullscreen = Some(EditorView {
                compare: self.view.compare,
                mode: self.view.mode,
                zoom: self.view.zoom,
                center: self.view.center,
            });
            self.view.compare = CompareMode::Single;
            self.view.set_fit();
            self.toast(tr("toast.fullscreen"), false);
        } else if let Some(v) = self.fullscreen.take() {
            self.view.compare = v.compare;
            self.view.mode = v.mode;
            self.view.zoom = v.zoom;
            self.view.center = v.center;
        }
        // The sharp render has another size now.
        self.tile_requested = None;
        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    fn toast(&mut self, text: impl Into<String>, error: bool) {
        self.toasts.push(Toast {
            text: text.into(),
            error,
            until: Instant::now() + Duration::from_secs(if error { 6 } else { 3 }),
        });
    }

    // ------------------------------------------------------------ images

    /// Runs `f` on a new thread; its [`Msg`] arrives in `handle_messages`.
    fn run_task<F>(&mut self, label: &str, f: F)
    where
        F: FnOnce() -> anyhow::Result<Msg> + Send + 'static,
    {
        self.busy = Some(label.to_string());
        let c = self.ctx.clone();
        tasks::spawn(&self.msg_tx, move || c.request_repaint(), f);
    }

    /// Opens files next to the images already open (the strip); nothing open is replaced.
    fn open_paths(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            self.run_task(tr("busy.opening"), move || tasks::open_file(p, true));
        }
    }

    fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter(tr("dialog.images"), &["jpg", "jpeg", "png", "tif", "tiff"])
            .pick_files()
        {
            self.open_paths(p);
        }
    }

    /// Makes `img` the active image. Its settings are `restored` (an edit-later file) or else the
    /// current stack without local adjustments (they belong to the other picture). With `img.add` the
    /// image that was active stays open in the strip, with its own settings and history.
    fn set_image(&mut self, img: LoadedImage, restored: Option<Settings>) {
        if img.add {
            if let Some(cur) = self.park_active() {
                self.others.insert(self.active_slot, cur);
                self.active_slot = self.others.len();
            }
        }
        match restored {
            Some(s) => {
                self.settings = s;
                self.settings.clamp();
            }
            None => {
                for f in &mut self.settings.stack {
                    f.locals.clear();
                }
            }
        }
        self.edit_later = false;
        let src = Arc::new(Source::new(self.next_image_id, img.full.clone()));
        self.thumbs.reset(src.image_id);
        self.next_image_id += 1;
        if let Origin::File(path) = &img.origin {
            if self.demo.is_none() {
                self.prefs.add_recent_file(path.clone());
                self.save_prefs();
            }
        }
        let original_tex = self.ctx.load_texture(
            "original",
            Display::of(&src.proxy).color_image(),
            TextureOptions::LINEAR,
        );
        self.view.reset_for(src.full.w, src.full.h);
        self.toast(trf("toast.opened", &[&img.name]), false);
        let small_lin = Arc::new(colorazo_core::space::to_linear(&src.small));
        self.panel.local.reset();
        self.doc = Some(Doc {
            small_lin,
            name: img.name,
            src,
            origin: img.origin,
            bit_depth: img.bit_depth,
            meta: img.meta,
            save_path: None,
            original_tex,
            after_tex: None,
            histogram: None,
            tile: None,
        });
        self.tile_requested = None;
        self.history = History::new(tr("history.open"), self.settings.clone());
        self.request_preview(false);
    }

    /// Takes the active image out of the editor (to park it in `others`).
    fn park_active(&mut self) -> Option<Parked> {
        let doc = self.doc.take()?;
        let fresh = History::new(tr("history.open"), self.settings.clone());
        Some(Parked {
            doc,
            settings: self.settings.clone(),
            history: std::mem::replace(&mut self.history, fresh),
            local: std::mem::take(&mut self.panel.local),
            edit_later: std::mem::replace(&mut self.edit_later, false),
        })
    }

    /// Makes a parked image the active one.
    fn activate(&mut self, p: Parked) {
        let mut doc = p.doc;
        doc.tile = None;
        self.thumbs.reset(doc.src.image_id);
        self.view.reset_for(doc.src.full.w, doc.src.full.h);
        self.doc = Some(doc);
        self.settings = p.settings;
        self.history = p.history;
        self.panel.local = p.local;
        self.panel.tool = None;
        self.edit_later = p.edit_later;
        self.hover = None;
        self.tile_requested = None;
        self.request_preview(false);
    }

    /// Shows the image at strip position `i`.
    fn switch_to(&mut self, i: usize) {
        if i == self.active_slot || i > self.others.len() {
            return;
        }
        let Some(cur) = self.park_active() else {
            return;
        };
        self.others.insert(self.active_slot, cur);
        let p = self.others.remove(i);
        self.active_slot = i;
        self.activate(p);
    }

    /// Every open image in strip order: (image, is it the active one).
    fn open_images(&self) -> Vec<(&Doc, bool)> {
        let mut v: Vec<(&Doc, bool)> = self.others.iter().map(|p| (&p.doc, false)).collect();
        if let Some(d) = &self.doc {
            v.insert(self.active_slot.min(v.len()), (d, true));
        }
        v
    }

    /// Closes the images with these ids (after Save / Save All).
    fn close_ids(&mut self, ids: &[u64]) {
        let mut i = 0;
        while i < self.others.len() {
            if ids.contains(&self.others[i].doc.src.image_id) {
                self.others.remove(i);
                if i < self.active_slot {
                    self.active_slot -= 1;
                }
            } else {
                i += 1;
            }
        }
        self.active_slot = self.active_slot.min(self.others.len());
        if self
            .doc
            .as_ref()
            .is_some_and(|d| ids.contains(&d.src.image_id))
        {
            self.close_doc();
        }
    }

    /// Closes the active image; the next open image (if any) becomes active.
    fn close_doc(&mut self) {
        self.doc = None;
        self.panel.local.reset();
        self.panel.tool = None;
        if !self.others.is_empty() {
            let i = self.active_slot.min(self.others.len() - 1);
            let p = self.others.remove(i);
            self.active_slot = i;
            self.activate(p);
            return;
        }
        self.active_slot = 0;
        self.edit_later = false;
        self.thumbs.reset(0);
    }

    fn fetch(&mut self) {
        self.run_task(tr("busy.fetching"), tasks::fetch_from_photocraft);
    }

    /// A file name without folder and extension, for Save As and Quick Export.
    fn stem(doc: &Doc) -> String {
        let n = match &doc.origin {
            Origin::File(p) => p
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            _ => doc.name.clone(),
        };
        n.replace(['/', '\\', ':', '(', ')'], "").trim().to_string()
    }

    /// Where Save writes without asking: the file the image came from (or was last saved to).
    fn file_path(doc: &Doc) -> Option<PathBuf> {
        doc.save_path.clone().or_else(|| match &doc.origin {
            Origin::File(p) => Some(p.clone()),
            _ => None,
        })
    }

    fn is_tiff(p: &Path) -> bool {
        azo_io::Format::from_path(p).ok() == Some(azo_io::Format::Tiff)
    }

    fn save_job(doc: &Doc, settings: &Settings, path: PathBuf, edit_later: bool) -> tasks::SaveJob {
        tasks::SaveJob {
            id: doc.src.image_id,
            full: doc.src.full.clone(),
            settings: settings.clone(),
            edit_later: edit_later && Self::is_tiff(&path),
            path,
            bit_depth: doc.bit_depth.max(8),
            meta: doc.meta.clone(),
        }
    }

    /// Save (BUILD_PLAN §10): overwrites the file in its own format, then closes the image. Save As, an
    /// image without a file, or "Save and edit later" on a JPEG/PNG asks for a name first.
    fn save(&mut self, save_as: bool) {
        let Some(doc) = &self.doc else { return };
        let later = self.edit_later;
        let path = match Self::file_path(doc) {
            Some(p) if !save_as && (!later || Self::is_tiff(&p)) => Some(p),
            _ => {
                let mut d = rfd::FileDialog::new();
                d = if later {
                    // Only TIFF can keep the original and the settings.
                    d.add_filter("TIFF", &["tif"])
                        .set_file_name(format!("{}.tif", Self::stem(doc)))
                } else {
                    d.add_filter("TIFF", &["tif"])
                        .add_filter("JPEG", &["jpg"])
                        .add_filter("PNG", &["png"])
                        .set_file_name(format!("{}_CLZ.tif", Self::stem(doc)))
                };
                if let Origin::File(src) = &doc.origin {
                    if let Some(dir) = src.parent() {
                        d = d.set_directory(dir);
                    }
                }
                d.save_file()
            }
        };
        let Some(path) = path else { return };
        let doc = self.doc.as_mut().expect("checked above");
        doc.save_path = Some(path.clone());
        let job = Self::save_job(doc, &self.settings, path, later);
        self.run_task(tr("busy.saving"), move || tasks::save_files(vec![job]));
        self.record_last_edit();
    }

    /// Where Save All writes an image without asking. "Save and edit later" on a JPEG/PNG writes a TIFF
    /// next to it (numbered if that name is taken). `None` for images without a file (clipboard).
    fn save_all_path(doc: &Doc, later: bool) -> Option<PathBuf> {
        let p = Self::file_path(doc)?;
        if !later || Self::is_tiff(&p) {
            return Some(p);
        }
        let tif = p.with_extension("tif");
        if !tif.exists() {
            return Some(tif);
        }
        let stem = p.file_stem()?.to_string_lossy().into_owned();
        Some(tasks::quick_export_path(p.parent()?, &stem, "tif"))
    }

    /// Save All: every open image that came from a file is saved in place and closed.
    fn save_all(&mut self) {
        let Some(doc) = &self.doc else { return };
        let mut jobs = Vec::new();
        let mut skipped = 0;
        let all = std::iter::once((doc, &self.settings, self.edit_later)).chain(
            self.others
                .iter()
                .map(|p| (&p.doc, &p.settings, p.edit_later)),
        );
        for (doc, s, later) in all {
            match Self::save_all_path(doc, later) {
                Some(path) => jobs.push(Self::save_job(doc, s, path, later)),
                None => skipped += 1,
            }
        }
        if skipped > 0 {
            self.toast(trf("toast.save_all_skipped", &[&skipped]), false);
        }
        if jobs.is_empty() {
            return;
        }
        self.run_task(tr("busy.saving"), move || tasks::save_files(jobs));
        self.record_last_edit();
    }

    /// Quick Export (File › Export As): writes `<name>_CLZ` without a dialog; the image stays open.
    fn quick_export(&mut self, format: crate::prefs::ExportFormat) {
        let Some(doc) = &self.doc else { return };
        let dir = self
            .prefs
            .export_folder
            .clone()
            .or_else(|| match &doc.origin {
                Origin::File(p) => p.parent().map(|d| d.to_path_buf()),
                _ => None,
            })
            .or_else(|| {
                directories::UserDirs::new().and_then(|u| u.picture_dir().map(|p| p.to_path_buf()))
            })
            .unwrap_or_else(std::env::temp_dir);
        let path = tasks::quick_export_path(&dir, &Self::stem(doc), format.ext());
        let (full, s, meta, jq) = (
            doc.src.full.clone(),
            self.settings.clone(),
            doc.meta.clone(),
            self.prefs.jpeg_quality,
        );
        self.run_task(tr("busy.exporting"), move || {
            tasks::quick_export(full, s, path, format, jq, meta)
        });
        self.record_last_edit();
    }

    /// The bottom bar's main button: Apply (PhotoCraft, clipboard) or Save / Save All (files).
    fn finish(&mut self) {
        let Some(doc) = &self.doc else { return };
        let (full, s) = (doc.src.full.clone(), self.settings.clone());
        match doc.origin.clone() {
            Origin::PhotoCraft(from) => {
                self.run_task(tr("busy.sending"), move || {
                    tasks::apply_to_photocraft(full, s, from)
                });
                self.record_last_edit();
            }
            Origin::Clipboard => {
                self.run_task(tr("busy.copying"), move || {
                    tasks::apply_to_clipboard(full, s)
                });
                self.record_last_edit();
            }
            Origin::File(_) if !self.others.is_empty() => self.save_all(),
            Origin::File(_) => self.save(false),
        }
    }

    /// Cancel: closes the image without saving; in linked mode PhotoCraft keeps its image unchanged.
    fn cancel(&mut self) {
        self.close_doc();
        self.toast(tr("toast.closed"), false);
        if self.linked {
            self.send_to_background();
        }
    }

    /// Answer to "Continue editing?" for an edit-later TIFF.
    fn finish_later_prompt(&mut self, continue_editing: bool) {
        let Some(mut img) = self.later_prompt.take() else {
            return;
        };
        let Some((mut orig, settings)) = img.later.take() else {
            return;
        };
        if !continue_editing {
            self.set_image(*img, None);
            return;
        }
        let path = match &img.origin {
            Origin::File(p) => Some(p.clone()),
            _ => None,
        };
        orig.add = img.add;
        // The restored settings become the first History step of this image.
        self.set_image(*orig, Some(*settings));
        self.edit_later = true;
        if let Some(doc) = &mut self.doc {
            doc.save_path = path;
        }
    }

    /// Adds or removes the tray icon to match the preference.
    fn sync_tray(&mut self) {
        match (self.prefs.keep_in_tray, self.tray.is_some()) {
            (true, false) => {
                let c = self.ctx.clone();
                match crate::tray::create(self.msg_tx.clone(), move || c.request_repaint()) {
                    Ok(t) => self.tray = Some(t),
                    Err(e) => self.toast(trf("toast.tray_failed", &[&format!("{e:#}")]), true),
                }
            }
            (false, true) => self.tray = None,
            _ => {}
        }
    }

    /// After Apply/Cancel in linked mode: back to the tray if it is on, else minimise.
    fn send_to_background(&mut self) {
        self.set_fullscreen(false);
        if self.tray.is_some() {
            crate::tray::hide();
        } else {
            self.ctx
                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
    }

    fn bring_to_front(&self) {
        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    /// Messages from the background tasks.
    fn handle_tasks(&mut self) {
        while let Ok(m) = self.msg_rx.try_recv() {
            self.busy = None;
            match m {
                Msg::Loaded(img) if img.later.is_some() => self.later_prompt = Some(img),
                Msg::Loaded(img) => {
                    let from_pc = matches!(img.origin, Origin::PhotoCraft(_));
                    self.set_image(*img, None);
                    if from_pc {
                        self.bring_to_front();
                    }
                }
                Msg::Info(t) => self.toast(t, false),
                Msg::Error(t) => self.toast(t, true),
                Msg::Exported(name) => self.toast(trf("toast.exported", &[&name]), false),
                Msg::Applied(t) => {
                    self.close_doc();
                    self.toast(t, false);
                    self.send_to_background();
                }
                Msg::Quit => {
                    self.quitting = true;
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Msg::FetchRequested => self.fetch(),
                Msg::Show => self.bring_to_front(),
                Msg::Saved { ids, text, error } => {
                    if !text.is_empty() {
                        self.toast(text, error);
                    }
                    self.close_ids(&ids);
                }
                Msg::OpenFiles(files) => self.open_paths(files),
            }
        }
    }

    /// Help › User guide: `docs/user-guide.html` next to the program (installed), else in the working
    /// folder (development). Opened in the system's browser.
    fn open_user_guide(&mut self) {
        let guide = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("docs").join("user-guide.html")))
            .filter(|p| p.is_file())
            .or_else(|| Some(PathBuf::from("docs/user-guide.html")).filter(|p| p.is_file()));
        let Some(p) = guide else {
            self.toast(tr("toast.guide_missing"), false);
            return;
        };
        #[cfg(windows)]
        let r = std::process::Command::new("explorer").arg(&p).spawn();
        #[cfg(target_os = "macos")]
        let r = std::process::Command::new("open").arg(&p).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let r = std::process::Command::new("xdg-open").arg(&p).spawn();
        if let Err(e) = r {
            self.toast(format!("{e}"), true);
        }
    }

    /// Help › About.
    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about {
            return;
        }
        let (enter, esc) = azo_ui::widgets::dialog_keys(ctx);
        if enter || esc {
            self.about = false;
        }
        egui::Window::new(tr("menu.about"))
            .open(&mut self.about)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.heading("Colorazo");
                ui.label(format!(
                    "{} {}",
                    tr("about.version"),
                    env!("CARGO_PKG_VERSION")
                ));
                ui.label(tr("about.text"));
                ui.hyperlink("https://github.com/btx-007/Colorazo");
            });
    }

    /// "Continue editing?" for an edit-later TIFF.
    fn later_window(&mut self, ctx: &egui::Context) {
        let Some(img) = &self.later_prompt else {
            return;
        };
        let mut answer = None;
        // Enter = continue editing; Esc = open just the result (the dialog has no cancel).
        let (enter, esc) = azo_ui::widgets::dialog_keys(ctx);
        egui::Window::new(tr("later.title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(trf("later.text", &[&img.name]));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if azo_ui::widgets::default_button(ui, tr("later.continue"), enter) {
                        answer = Some(true);
                    }
                    if azo_ui::widgets::cancel_button(ui, tr("later.open_result"), esc) {
                        answer = Some(false);
                    }
                });
            });
        if let Some(a) = answer {
            self.finish_later_prompt(a);
        }
    }

    /// Thumbnails of the open images at the bottom of the view; a click shows that image.
    fn image_strip(&self, ui: &mut egui::Ui, rect: egui::Rect) -> Option<usize> {
        const H: f32 = 56.0;
        let images = self.open_images();
        let mut picked = None;
        let w = (images.len() as f32 * (H * 1.5 + 8.0) + 16.0).min(rect.width() - 40.0);
        let strip = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.bottom() - 46.0 - H / 2.0),
            egui::vec2(w, H + 16.0),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(strip)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(20, 20, 20, 215))
            .corner_radius(6.0)
            .inner_margin(6.0)
            .show(&mut child, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("image_strip")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, (doc, active)) in images.iter().enumerate() {
                                let tex = doc.after_tex.as_ref().unwrap_or(&doc.original_tex);
                                let [tw, th] = tex.resolution();
                                let k = (H / th.max(1) as f32).min(H * 1.5 / tw.max(1) as f32);
                                let size = egui::vec2(tw as f32 * k, th as f32 * k);
                                let r = ui
                                    .add(
                                        egui::Image::new(tex)
                                            .fit_to_exact_size(size)
                                            .sense(egui::Sense::click()),
                                    )
                                    .on_hover_text(&doc.name);
                                if *active {
                                    ui.painter().rect_stroke(
                                        r.rect.expand(1.5),
                                        2.0,
                                        egui::Stroke::new(2.0, panel::YELLOW),
                                        egui::StrokeKind::Outside,
                                    );
                                }
                                if r.clicked() {
                                    picked = Some(i);
                                }
                            }
                        });
                    });
            });
        picked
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
        self.handle_tasks();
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
                    before,
                } => {
                    let Some(doc) = &mut self.doc else { continue };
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
        let (limit, max_side) = if self.fullscreen.is_some() {
            // Shrunk to the pixels on screen: sharp, and small enough for the graphics card.
            let side = region.w.max(region.h) as f32 * self.view.zoom.min(1.0);
            (MAX_TILE_PIXELS_FULLSCREEN, Some(side.ceil() as u32))
        } else {
            (MAX_TILE_PIXELS, None)
        };
        let detail = self.view.zoom > proxy_scale * 1.05
            && (region.w as u64 * region.h as u64) <= limit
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
                max_side,
            });
        }
    }

    // ------------------------------------------------------------ UI parts

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.text_edit_focused();
        let full = self.fullscreen.is_some();
        // F or F11 starts and ends the full-screen preview; Esc ends it. A dialog keeps its own keys.
        if !self.dialog_open()
            && ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::F11)
                    || (!typing && i.consume_key(Modifiers::NONE, Key::F))
                    || (full && i.consume_key(Modifiers::NONE, Key::Escape))
            })
        {
            self.set_fullscreen(!full);
            return;
        }
        let (save_as, save) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
                i.consume_key(Modifiers::COMMAND, Key::S),
            )
        });
        if !self.linked && self.busy.is_none() {
            if save_as {
                self.save(true);
            } else if save {
                self.save(false);
            }
        }
        let (open, undo, redo, esc) = ctx.input_mut(|i| {
            (
                !self.linked && i.consume_key(Modifiers::COMMAND, Key::O),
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
        // Local adjustments of the focused filter: Delete, M, Ctrl+C / Ctrl+V, Esc. They are invisible in
        // full screen, so their keys pause there.
        if !self.dialog_open() && !full {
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
        // Dropped files open next to the images already open (BUILD_PLAN §10).
        if !dropped.is_empty() && !self.linked {
            self.open_paths(dropped);
        }
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let has = self.doc.is_some() && self.busy.is_none();
            ui.menu_button(tr("menu.file"), |ui| {
                if !self.linked {
                    if ui
                        .button(format!("{}  (Ctrl+O)", tr("menu.open")))
                        .clicked()
                    {
                        ui.close();
                        self.open_dialog();
                    }
                    ui.menu_button(tr("menu.open_recent"), |ui| {
                        if self.prefs.recent_files.is_empty() {
                            ui.weak(tr("menu.none"));
                        }
                        for p in self.prefs.recent_files.clone() {
                            if ui.button(p.display().to_string()).clicked() {
                                ui.close();
                                self.open_paths(vec![p]);
                            }
                        }
                    });
                    ui.separator();
                    if ui
                        .add_enabled(
                            has,
                            egui::Button::new(format!("{}  (Ctrl+S)", tr("menu.save"))),
                        )
                        .clicked()
                    {
                        ui.close();
                        self.save(false);
                    }
                    if ui
                        .add_enabled(
                            has,
                            egui::Button::new(format!("{}  (Ctrl+Shift+S)", tr("menu.save_as"))),
                        )
                        .clicked()
                    {
                        ui.close();
                        self.save(true);
                    }
                    if ui
                        .add_enabled(has, egui::Button::new(tr("menu.save_all")))
                        .on_hover_text(tr("menu.save_all_hint"))
                        .clicked()
                    {
                        ui.close();
                        self.save_all();
                    }
                }
                ui.menu_button(tr("menu.export_as"), |ui| {
                    for f in crate::prefs::ExportFormat::ALL {
                        if ui.add_enabled(has, egui::Button::new(f.label())).clicked() {
                            ui.close();
                            self.quick_export(f);
                        }
                    }
                });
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
                if ui
                    .checkbox(&mut self.prefs.keep_in_tray, tr("prefs.keep_in_tray"))
                    .on_hover_text(tr("prefs.keep_in_tray_hint"))
                    .changed()
                {
                    self.save_prefs();
                    self.sync_tray();
                }
                if ui.button(tr("menu.quit")).clicked() {
                    ui.close();
                    self.quitting = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("PhotoCraft", |ui| {
                if ui.button(tr("menu.start_linked")).clicked() {
                    ui.close();
                    self.linked = true;
                    self.run_task(tr("busy.starting_pc"), tasks::start_linked_photocraft);
                }
                if ui
                    .button(format!("{}  (Ctrl+Alt+C)", tr("menu.fetch")))
                    .clicked()
                {
                    ui.close();
                    self.fetch();
                }
                if ui.button(tr("menu.paste")).clicked() {
                    ui.close();
                    self.run_task(tr("busy.pasting"), tasks::paste_clipboard);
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
                ui.separator();
                if ui
                    .add_enabled(
                        self.doc.is_some(),
                        egui::Button::new(format!("{}  (F)", tr("menu.fullscreen"))),
                    )
                    .clicked()
                {
                    ui.close();
                    self.set_fullscreen(true);
                }
            });
            ui.menu_button(tr("menu.help"), |ui| {
                if ui.button(tr("menu.user_guide")).clicked() {
                    ui.close();
                    self.open_user_guide();
                }
                if ui.button(tr("menu.about")).clicked() {
                    ui.close();
                    self.about = true;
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
            if ui
                .add_enabled(self.doc.is_some(), egui::Button::new("⛶"))
                .on_hover_text(format!("{}  (F)", tr("menu.fullscreen")))
                .clicked()
            {
                self.set_fullscreen(true);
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
            let src = match self.doc.as_ref().map(|d| &d.origin) {
                Some(Origin::PhotoCraft(_)) => tr("source.photocraft"),
                Some(Origin::Clipboard) => tr("source.clipboard"),
                Some(Origin::File(_)) => tr("source.standalone"),
                None if self.linked => tr("source.linked_waiting"),
                None => "",
            };
            if !src.is_empty() {
                ui.label(src);
                ui.separator();
            }
            if let Some(b) = &self.busy {
                ui.spinner();
                ui.label(b.as_str());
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
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let has = self.doc.is_some() && self.busy.is_none();
                let apply_label = match self.doc.as_ref().map(|d| &d.origin) {
                    Some(Origin::File(_)) if !self.others.is_empty() => tr("button.save_all"),
                    Some(Origin::File(_)) | None => tr("button.save"),
                    _ => tr("button.apply"),
                };
                if ui
                    .add_enabled(has, egui::Button::new(format!("  {apply_label}  ")))
                    .clicked()
                {
                    self.finish();
                }
                if ui
                    .add_enabled(self.doc.is_some(), egui::Button::new(tr("button.cancel")))
                    .on_hover_text(tr("button.cancel_hint"))
                    .clicked()
                {
                    self.cancel();
                }
                // Only files can be saved for later; in linked mode Apply sends back to PhotoCraft.
                let can_later = !self.linked
                    && matches!(self.doc.as_ref().map(|d| &d.origin), Some(Origin::File(_)));
                let mut later = self.edit_later && can_later;
                if ui
                    .add_enabled(
                        can_later,
                        egui::Checkbox::new(&mut later, tr("bottom.edit_later")),
                    )
                    .on_hover_text(tr("bottom.edit_later_tip"))
                    .on_disabled_hover_text(tr("bottom.edit_later_hint"))
                    .changed()
                {
                    self.edit_later = later;
                }
            });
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
        let full = self.fullscreen.is_some();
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
                    bg: if full {
                        Color32::BLACK
                    } else {
                        Color32::from_gray(40)
                    },
                    info: String::new(),
                };
                view::show(ui, &mut self.view, Some(layers))
            }
        };
        // Several open images: their thumbnails at the bottom of the view.
        if !full && self.others.len() + usize::from(self.doc.is_some()) > 1 {
            if let Some(i) = self.image_strip(ui, ui.max_rect()) {
                self.switch_to(i);
            }
        }
        let key = (self.view.zoom, self.view.center);
        if key != self.last_view {
            self.last_view = key;
            self.view_changed_at = Instant::now();
        }
        // The full-screen preview shows only the photo, without tools and handles.
        if full {
            return;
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
            || self.later_prompt.is_some()
            || self.about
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
    /// The sharp render of the current settings has arrived (full-screen screenshots wait for it).
    fn sharp_tile_ready(&self) -> bool {
        let tile = self.doc.as_ref().and_then(|d| d.tile.as_ref());
        tile.is_some_and(|t| t.0 == self.generation)
    }

    fn demo_tick(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.demo.take() else {
            return;
        };
        ctx.request_repaint_after(Duration::from_millis(30));
        match d.stage {
            0 if self.doc.is_some() && self.open_images().len() >= d.files => {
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
                if std::env::var_os("COLORAZO_FULLSCREEN").is_some() {
                    self.set_fullscreen(true);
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
                && self.thumbs.idle()
                && (self.fullscreen.is_none() || self.sharp_tile_ready()) =>
            {
                d.frames += 1;
                // Messages would cover the image strip.
                self.toasts.clear();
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
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_messages();
        self.demo_tick(ctx);
        self.shortcuts(ctx);
        let dragging = ctx.input(|i| i.pointer.any_down());
        self.schedule(dragging);
        if self.busy.is_some() || self.needs_full || self.shown_generation != self.generation {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        if std::mem::take(&mut self.start_in_background) {
            self.send_to_background();
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.tray.is_some() && !self.quitting {
            self.set_fullscreen(false);
            // "Keep running in the notification area": closing only hides the window.
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            crate::tray::hide();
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
        if self.doc.is_none() {
            self.set_fullscreen(false);
        }
        if self.fullscreen.is_none() {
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
        }
        egui::CentralPanel::no_frame().show(ui, |ui| self.image_view(ui));
        // Leaving every hovered entry (`None`) renders the current settings again.
        let h = self.frame_hover.take();
        self.set_hover(h);
        let mut out = LeftOut::default();
        left::dialogs(&ctx, &mut self.left, &mut self.library, &mut out);
        self.left_out(out);
        self.save_preset_dialog(&ctx);
        self.ai_window(&ctx);
        self.later_window(&ctx);
        self.about_window(&ctx);
        self.local_confirm(&ctx);
        self.queue_thumbs();
        self.toasts(&ctx);
    }
}
