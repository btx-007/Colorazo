//! Work that must not block the UI: opening, saving, the PhotoCraft link, the clipboard, the global
//! hotkey and the single-instance listener (BUILD_PLAN §10–11). Each task runs on its own thread and
//! reports back with a [`Msg`] through one channel; the UI drains that channel every frame.
//!
//! Adapted from Silverazo's `tasks.rs`. Colorazo keeps pixels sRGB-encoded (`Transfer::Encoded`), so a
//! file that is opened and saved without filters stays bit-identical.

use crate::i18n::{tr, trf};
use anyhow::Result;
use azo_io::{SaveOptions, Transfer};
use azo_link::COLORAZO;
use azo_link::{FetchedImage, LinkConfig, LinkError};
use colorazo_core::{render_via_proxy, ImageE, Settings};
use crossbeam_channel::Sender;
use std::path::PathBuf;
use std::sync::Arc;

/// Where the current image came from.
#[derive(Clone, Debug)]
pub enum Origin {
    File(PathBuf),
    PhotoCraft(FetchedImage),
    Clipboard,
}

pub struct LoadedImage {
    pub full: Arc<ImageE>,
    pub bit_depth: u8,
    /// ICC profile and EXIF of the opened file, written into saved files.
    pub meta: Arc<azo_io::Metadata>,
    pub name: String,
    pub origin: Origin,
    /// Open next to the images already open (several files were opened at once) instead of replacing
    /// the current one.
    pub add: bool,
    /// The file is a "Save and edit later" TIFF: its original image and the saved settings. The UI asks
    /// whether to continue editing (use these) or to open the result as a plain image.
    pub later: Option<(Box<LoadedImage>, Box<Settings>)>,
}

/// One image to save (Save, Save All).
pub struct SaveJob {
    /// `Source::image_id` of the image, so the UI can close it once it is saved.
    pub id: u64,
    pub full: Arc<ImageE>,
    pub settings: Settings,
    pub path: PathBuf,
    pub bit_depth: u8,
    pub meta: Arc<azo_io::Metadata>,
    /// Also store the original pixels and the settings in the TIFF (BUILD_PLAN §10).
    pub edit_later: bool,
}

pub enum Msg {
    Loaded(Box<LoadedImage>),
    /// Something finished; show the text.
    Info(String),
    Error(String),
    /// The Ctrl+Alt+C hotkey was pressed.
    FetchRequested,
    /// Bring the window to the front (second launch, or after a fetch).
    Show,
    /// Apply to PhotoCraft finished; the editor can be cleared.
    Applied(String),
    /// Quick Export wrote this file name.
    Exported(String),
    /// Save / Save All finished: these images were written and can be closed.
    Saved {
        ids: Vec<u64>,
        text: String,
        error: bool,
    },
    /// A second launch asked this Colorazo to open these files.
    OpenFiles(Vec<PathBuf>),
    /// Quit from the tray icon's menu (closing the window only hides it then).
    Quit,
}

/// Runs `f` on a new thread and sends its message; `wake` repaints the UI.
pub fn spawn<F>(tx: &Sender<Msg>, wake: impl Fn() + Send + 'static, f: F)
where
    F: FnOnce() -> Result<Msg> + Send + 'static,
{
    let tx = tx.clone();
    std::thread::spawn(move || {
        let msg = match f() {
            Ok(m) => m,
            Err(e) => Msg::Error(format!("{e:#}")),
        };
        let _ = tx.send(msg);
        wake();
    });
}

fn loaded(l: azo_io::Loaded, name: String, origin: Origin) -> Msg {
    Msg::Loaded(Box::new(LoadedImage {
        full: Arc::new(l.image),
        bit_depth: l.bit_depth,
        meta: Arc::new(l.meta),
        name,
        origin,
        add: false,
        later: None,
    }))
}

/// Opens a file. `add`: keep the images already open (several files opened at once).
pub fn open_file(path: PathBuf, add: bool) -> Result<Msg> {
    let l = azo_io::load_with(&path, Transfer::Encoded)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    // A "Save and edit later" TIFF also carries the original and the settings. A broken or unreadable
    // edit-later part only means the file opens as a plain image. So does another azo app's edit
    // (Silverazo's tag 65000): its processed image opens (BUILD_PLAN §10).
    let later = azo_io::read_edit_later_with(&path, Transfer::Encoded)
        .ok()
        .flatten()
        .filter(|e| e.tag == azo_io::COLORAZO_TAG)
        .and_then(|e| {
            let s: Settings = serde_json::from_str(&e.settings_json).ok()?;
            let Msg::Loaded(orig) = loaded(e.original, name.clone(), Origin::File(path.clone()))
            else {
                return None;
            };
            Some((orig, Box::new(s)))
        });
    let Msg::Loaded(mut img) = loaded(l, name, Origin::File(path)) else {
        unreachable!()
    };
    img.add = add;
    img.later = later;
    Ok(Msg::Loaded(img))
}

pub fn fetch_from_photocraft() -> Result<Msg> {
    let cfg = LinkConfig::load();
    let f = azo_link::fetch_active(&cfg, &COLORAZO)?;
    let l = azo_io::load_as_stored(&f.path, Transfer::Encoded)?;
    let name = format!("{} (PhotoCraft)", f.doc_name);
    Ok(loaded(l, name, Origin::PhotoCraft(f)))
}

pub fn paste_clipboard() -> Result<Msg> {
    let mut cb = arboard::Clipboard::new()?;
    let img = cb
        .get_image()
        .map_err(|_| anyhow::anyhow!(tr("toast.clipboard_empty").to_string()))?;
    // Clipboard images are 8-bit sRGB: code values / 255 are Colorazo's working values.
    let (w, h) = (img.width as u32, img.height as u32);
    if img.bytes.len() != (w * h * 4) as usize {
        anyhow::bail!("clipboard image has the wrong size");
    }
    let mut full = ImageE::new(w, h);
    for (p, c) in full.data.iter_mut().zip(img.bytes.as_chunks::<4>().0) {
        *p = [c[0], c[1], c[2]].map(|v| v as f32 / 255.0);
    }
    let l = azo_io::Loaded {
        image: full,
        bit_depth: 8,
        meta: Default::default(),
    };
    Ok(loaded(
        l,
        tr("source.clipboard_image").into(),
        Origin::Clipboard,
    ))
}

/// Full-resolution render. Whole-image measurements are taken on the preview proxy, exactly as the
/// preview does, so the result matches what was seen.
pub fn render_full(full: &ImageE, s: &Settings) -> ImageE {
    render_via_proxy(full, s, crate::render::PROXY_LONG_EDGE)
}

/// Renders and writes one image.
pub fn save_one(job: &SaveJob) -> Result<()> {
    let out = render_full(&job.full, &job.settings);
    let opt = SaveOptions {
        bit_depth: job.bit_depth,
        transfer: Transfer::Encoded,
        ..Default::default()
    };
    if job.edit_later {
        let json = serde_json::to_string(&job.settings)?;
        azo_io::save_edit_later(
            &job.path,
            &out,
            opt,
            &job.meta,
            &job.full,
            job.bit_depth,
            azo_io::COLORAZO_TAG,
            &json,
        )
    } else {
        azo_io::save_with_meta(&job.path, &out, opt, &job.meta)
    }
}

fn file_name(p: &std::path::Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Save / Save All: writes the images one after the other. Images that were written are reported in
/// `Msg::Saved::ids`; a failure does not stop the others.
pub fn save_files(jobs: Vec<SaveJob>) -> Result<Msg> {
    let mut ids = Vec::new();
    let mut names = Vec::new();
    let mut failed = Vec::new();
    for job in &jobs {
        match save_one(job) {
            Ok(()) => {
                ids.push(job.id);
                names.push(file_name(&job.path));
            }
            Err(e) => failed.push(trf(
                "toast.save_file_failed",
                &[&file_name(&job.path), &format!("{e:#}")],
            )),
        }
    }
    let mut text = match names.len() {
        0 => String::new(),
        1 => trf("toast.saved", &[&names[0]]),
        n => trf("toast.saved_n", &[&n.to_string()]),
    };
    for f in &failed {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(f);
    }
    Ok(Msg::Saved {
        ids,
        text,
        error: !failed.is_empty(),
    })
}

/// File name for Quick Export: `<stem>_CLZ.<ext>` in `dir`, with `_2`, `_3`… if it exists.
pub fn quick_export_path(dir: &std::path::Path, stem: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{stem}_CLZ.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("{stem}_CLZ_{n}.{ext}")))
        .find(|p| !p.exists())
        .expect("unbounded")
}

/// Quick Export (BUILD_PLAN §9.1): renders and writes without a dialog; the editor stays open.
pub fn quick_export(
    full: Arc<ImageE>,
    s: Settings,
    path: PathBuf,
    format: crate::prefs::ExportFormat,
    jpeg_quality: u8,
    meta: Arc<azo_io::Metadata>,
) -> Result<Msg> {
    let out = render_full(&full, &s);
    let bit_depth = match format {
        crate::prefs::ExportFormat::Tiff16 => 16,
        _ => 8,
    };
    azo_io::save_with_meta(
        &path,
        &out,
        SaveOptions {
            bit_depth,
            jpeg_quality: jpeg_quality.max(1),
            transfer: Transfer::Encoded,
            ..Default::default()
        },
        &meta,
    )?;
    Ok(Msg::Exported(
        path.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    ))
}

/// Sends the result back to PhotoCraft as a new layer; falls back to the clipboard when placing fails.
pub fn apply_to_photocraft(full: Arc<ImageE>, s: Settings, from: FetchedImage) -> Result<Msg> {
    let out = render_full(&full, &s);
    let cfg = LinkConfig::load();
    let path = azo_link::result_path(&cfg, &COLORAZO);
    azo_io::save(
        &path,
        &out,
        SaveOptions {
            bit_depth: if from.depth >= 16 { 16 } else { 8 },
            dpi: Some(from.dpi),
            transfer: Transfer::Encoded,
            ..Default::default()
        },
    )?;
    match azo_link::send_back(&cfg, &path, &from) {
        Ok(()) => Ok(Msg::Applied(trf("toast.applied", &[&COLORAZO.layer_name]))),
        // Link problems the user must fix first (wrong document, PhotoCraft closed…): report them.
        Err(e)
            if matches!(
                e.downcast_ref::<LinkError>(),
                Some(
                    LinkError::NotRunning
                        | LinkError::AuthFailed
                        | LinkError::NoDocument
                        | LinkError::DocumentChanged
                )
            ) =>
        {
            Err(e)
        }
        // Placing failed: fall back to the clipboard.
        Err(e) => {
            copy_to_clipboard(&out)?;
            Ok(Msg::Info(trf(
                "toast.applied_clipboard",
                &[&format!("{e:#}")],
            )))
        }
    }
}

/// Puts an (sRGB-encoded) image on the clipboard.
pub fn copy_to_clipboard(img: &ImageE) -> Result<()> {
    let code = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut rgba = Vec::with_capacity(img.data.len() * 4);
    for p in &img.data {
        rgba.extend_from_slice(&[code(p[0]), code(p[1]), code(p[2]), 255]);
    }
    arboard::Clipboard::new()?.set_image(arboard::ImageData {
        width: img.w as usize,
        height: img.h as usize,
        bytes: rgba.into(),
    })?;
    Ok(())
}

pub fn apply_to_clipboard(full: Arc<ImageE>, s: Settings) -> Result<Msg> {
    copy_to_clipboard(&render_full(&full, &s))?;
    Ok(Msg::Applied(tr("toast.copied_result").to_string()))
}

pub fn start_linked_photocraft() -> Result<Msg> {
    let mut cfg = LinkConfig::load();
    Ok(Msg::Info(match azo_link::launch::start_linked(&mut cfg)? {
        azo_link::launch::Started::AlreadyRunning => tr("toast.pc_running").to_string(),
        azo_link::launch::Started::Started { port } => trf("toast.pc_started", &[&port]),
    }))
}

/// Listens on the instance port. Returns `false` if another Colorazo already listens there: then `files`
/// were handed to that one (it opens them and comes to the front) and the caller should exit.
///
/// Protocol (one connection, UTF-8 lines): `open <absolute path>` per file, then `show`.
pub fn single_instance(
    tx: Sender<Msg>,
    wake: impl Fn() + Send + Clone + 'static,
    files: &[PathBuf],
) -> bool {
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], COLORAZO.instance_port));
    let listener = match TcpListener::bind(addr) {
        Ok(l) => l,
        Err(_) => {
            if let Ok(mut s) = TcpStream::connect(addr) {
                let _ = s.write_all(forward_message(files).as_bytes());
            }
            return false;
        }
    };
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let _ = conn.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let (files, show) = parse_forward(BufReader::new(conn).lines().map_while(|l| l.ok()));
            if show || !files.is_empty() {
                crate::tray::reveal();
            }
            if !files.is_empty() {
                let _ = tx.send(Msg::OpenFiles(files));
            }
            if show {
                let _ = tx.send(Msg::Show);
            }
            wake();
        }
    });
    true
}

/// What a second launch sends to the running Colorazo. Paths are made absolute: the running one has
/// another working folder.
pub fn forward_message(files: &[PathBuf]) -> String {
    let mut m = String::new();
    for f in files {
        let abs = std::path::absolute(f).unwrap_or_else(|_| f.clone());
        m.push_str(&format!("open {}\n", abs.display()));
    }
    m.push_str("show\n");
    m
}

/// Reads the lines of [`forward_message`] until `show`: (files to open, show the window).
pub fn parse_forward(lines: impl Iterator<Item = String>) -> (Vec<PathBuf>, bool) {
    let mut files = Vec::new();
    for l in lines {
        let l = l.trim_end_matches(['\r', '\n']);
        if l == "show" {
            return (files, true);
        }
        if let Some(p) = l.strip_prefix("open ") {
            if !p.is_empty() {
                files.push(PathBuf::from(p));
            }
        }
    }
    (files, false)
}

/// Registers the global hotkey Ctrl+Alt+C. Must be called on the main thread; keep the returned manager
/// alive. Presses are forwarded as [`Msg::FetchRequested`].
pub fn register_hotkey(
    tx: Sender<Msg>,
    wake: impl Fn() + Send + 'static,
) -> Result<global_hotkey::GlobalHotKeyManager> {
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
    let manager = GlobalHotKeyManager::new()?;
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyC);
    manager
        .register(hotkey)
        .map_err(|e| anyhow::anyhow!(trf("toast.hotkey_taken", &[&e])))?;
    std::thread::spawn(move || {
        let rx = GlobalHotKeyEvent::receiver();
        while let Ok(ev) = rx.recv() {
            if ev.id == hotkey.id() && ev.state == HotKeyState::Pressed {
                // A window hidden in the tray does not run its UI loop; show it first.
                crate::tray::reveal();
                let _ = tx.send(Msg::FetchRequested);
                wake();
            }
        }
    });
    Ok(manager)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_launch_forwards_its_files() {
        let files = vec![PathBuf::from("a b.jpg"), PathBuf::from("C:\\x\\ü.tif")];
        let m = forward_message(&files);
        assert!(m.ends_with("show\n"));
        let (got, show) = parse_forward(m.lines().map(String::from));
        assert!(show);
        assert_eq!(got.len(), 2);
        assert!(got.iter().all(|p| p.is_absolute()), "{got:?}");
        assert!(got[0].ends_with("a b.jpg"));
        assert!(got[1].ends_with("ü.tif"));
        // An older Silverazo only sends "show".
        let (got, show) = parse_forward(["show".to_string()].into_iter());
        assert!(got.is_empty() && show);
    }

    #[test]
    fn quick_export_numbers_existing_names() {
        let dir = std::env::temp_dir().join("colorazo-qe-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p1 = quick_export_path(&dir, "dog", "jpg");
        assert!(p1.ends_with("dog_CLZ.jpg"));
        std::fs::write(&p1, b"x").unwrap();
        let p2 = quick_export_path(&dir, "dog", "jpg");
        assert!(p2.ends_with("dog_CLZ_2.jpg"));
        std::fs::write(&p2, b"x").unwrap();
        assert!(quick_export_path(&dir, "dog", "jpg").ends_with("dog_CLZ_3.jpg"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn test_image() -> Arc<ImageE> {
        let mut full = ImageE::new(48, 32);
        for (i, p) in full.data.iter_mut().enumerate() {
            *p = [(i % 48) as f32 / 47.0, 0.4, 0.1].map(|v| (v * 255.0).round() / 255.0);
        }
        Arc::new(full)
    }

    fn job(full: &Arc<ImageE>, s: &Settings, path: &std::path::Path, later: bool) -> SaveJob {
        SaveJob {
            id: 7,
            full: full.clone(),
            settings: s.clone(),
            path: path.to_path_buf(),
            bit_depth: 8,
            meta: Default::default(),
            edit_later: later,
        }
    }

    /// Phase 8 acceptance: an edit-later TIFF reopens with the original and the settings (local
    /// adjustments included), and the file's first image is the result.
    #[test]
    fn edit_later_save_reopens_with_original_and_settings() {
        let dir = std::env::temp_dir().join("colorazo-later-test");
        std::fs::create_dir_all(&dir).unwrap();
        let full = test_image();
        let mut s = Settings::default();
        s.add(colorazo_core::FilterKind::Bw).unwrap();
        s.stack[0].locals.push(colorazo_core::stack::LocalAdj::new(
            "Punto ñ".into(),
            azo_core::settings::LocalShape::point([0.5, 0.5]),
        ));
        let path = dir.join("later.tif");
        let Msg::Saved { ids, error, .. } = save_files(vec![job(&full, &s, &path, true)]).unwrap()
        else {
            panic!("expected Saved")
        };
        assert_eq!(ids, vec![7]);
        assert!(!error);
        let Msg::Loaded(img) = open_file(path.clone(), false).unwrap() else {
            panic!("expected Loaded")
        };
        let (orig, back) = img.later.expect("edit-later data");
        assert_eq!(*back, s, "settings come back unchanged");
        assert_eq!(orig.full.data, full.data, "original kept bit for bit");
        // The main image is the black-and-white result.
        let p = img.full.data[5];
        assert!(
            (p[0] - p[1]).abs() < 1e-2 && (p[1] - p[2]).abs() < 1e-2,
            "{p:?}"
        );
        // A normal save has no edit-later part, and an empty stack writes the input unchanged.
        let plain = dir.join("plain.tif");
        save_files(vec![job(&full, &Settings::default(), &plain, false)]).unwrap();
        let Msg::Loaded(img) = open_file(plain, false).unwrap() else {
            panic!()
        };
        assert!(img.later.is_none());
        assert_eq!(img.full.data, full.data);
    }

    /// A Silverazo edit-later TIFF opens in Colorazo as its processed image.
    #[test]
    fn a_silverazo_edit_opens_as_its_result() {
        let dir = std::env::temp_dir().join("colorazo-later-test");
        std::fs::create_dir_all(&dir).unwrap();
        let full = test_image();
        let path = dir.join("silverazo.tif");
        let opt = SaveOptions {
            bit_depth: 8,
            transfer: Transfer::Encoded,
            ..Default::default()
        };
        azo_io::save_edit_later(
            &path,
            &full,
            opt,
            &Default::default(),
            &full,
            8,
            azo_io::SILVERAZO_TAG,
            "{}",
        )
        .unwrap();
        let Msg::Loaded(img) = open_file(path, false).unwrap() else {
            panic!()
        };
        assert!(img.later.is_none());
    }
}
