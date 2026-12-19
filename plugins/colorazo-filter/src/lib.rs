//! # Colorazo — PhotoCraft filter plug-in (BUILD_PLAN §11; the same ABI as Silverazo's plug-in)
//!
//! A WebAssembly module with **no imports** that PhotoCraft lists under Filter › Plug-ins. It applies one
//! of Colorazo's plug-in-safe built-in presets with a few sliders, using the `lite` pipeline of
//! `colorazo-core` (all pixel math is there). It cannot start the Colorazo app: PhotoCraft plug-ins get no
//! host functions at all. For the full editor, use Ctrl+Alt+C (the PhotoCraft link).
//!
//! ABI v1, as PhotoCraft checks it (see `Silverazo/docs/photocraft-api-findings.md`):
//!
//! * `memory` — the exported linear memory.
//! * `pc_abi_version() -> i32` — 1.
//! * `pc_manifest() -> i64` — `(len << 32) | ptr` of the manifest JSON (≤ 64 KiB).
//! * `pc_alloc(size) -> ptr` — memory for the pixels and the parameters (0 = out of memory).
//! * `pc_filter(buf, buf_len, width, height, channels, format, params, params_len) -> i32` — one tile,
//!   in place. `buf_len` is in bytes; pixels are interleaved little-endian `f32`;
//!   `format = depth | alpha << 8 | mode << 16`; `params` is JSON with the slider values and `_image`.
//!
//! PhotoCraft creates a fresh instance for every tile, so nothing is kept between calls.
//!
//! The module links Rust's standard library: on `wasm32-unknown-unknown` it has no imports, and it turns
//! `sqrt`/`floor` into single WebAssembly instructions. A test checks that the import section stays empty.
//!
//! On the host (tests), the crate is an ordinary library: [`manifest`] and [`filter`] are the same
//! functions the wasm exports call.

use colorazo_core::lite::{self, LiteError, LiteParams, Tile, ADJUST_RANGE, STRENGTH_RANGE};
use colorazo_core::settings::Range;
use serde::Deserialize;

/// Plug-in id (1–64 of `A-Z a-z 0-9 . _ -`).
pub const ID: &str = "org.colorazo.color";
/// Menu name.
pub const NAME: &str = "Colorazo";

/// `pc_filter` result: success.
pub const OK: i32 = 0;
/// `pc_filter` result: the parameters could not be read or name an unknown look / choice.
pub const ERR_PARAMS: i32 = 1;
/// `pc_filter` result: a colour mode other than RGB or Grayscale (BUILD_PLAN §11.4).
pub const ERR_MODE: i32 = 2;
/// `pc_filter` result: the pixel buffer does not match width × height × channels.
pub const ERR_BUFFER: i32 = 3;

/// PhotoCraft's colour modes in `format >> 16`.
const MODE_GRAY: i32 = 1;
const MODE_RGB: i32 = 3;

/// A JSON string literal (the texts here never need more than `"` and `\` escaped).
fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

fn number(r: Range) -> String {
    format!(
        r#"{{"type":"number","min":{},"max":{},"default":{},"unit":"%"}}"#,
        r.min, r.max, r.default
    )
}

fn choice(options: &[String], default: &str) -> String {
    let list: Vec<String> = options.iter().map(|o| q(o)).collect();
    format!(
        r#"{{"type":"choice","options":[{}],"default":{}}}"#,
        list.join(","),
        q(default)
    )
}

/// The manifest JSON. Parameters are written in the order the dialog should show them.
pub fn manifest() -> String {
    let looks = lite::look_choices();
    let params = [
        ("look", choice(&looks, &looks[0])),
        ("strength", number(STRENGTH_RANGE)),
        ("saturation", number(ADJUST_RANGE)),
        ("warmth", number(ADJUST_RANGE)),
        ("contrast", number(ADJUST_RANGE)),
        ("dodge_burn", number(lite::DODGE_BURN_RANGE)),
    ];
    let params: Vec<String> = params
        .iter()
        .map(|(k, v)| format!("{}:{}", q(k), v))
        .collect();
    format!(
        concat!(
            r#"{{"id":{},"name":{},"version":{},"kind":"filter","author":"Colorazo","#,
            r#""description":{},"overlap":{},"area":"content","params":{{{}}}}}"#
        ),
        q(ID),
        q(NAME),
        q(env!("CARGO_PKG_VERSION")),
        q(
            "Colorazo's built-in colour presets. Lite version: only the presets that work tile by tile, \
           wide blurs limited. For the full editor press Ctrl+Alt+C."
        ),
        lite::OVERLAP,
        params.join(",")
    )
}

/// The `_image` part of the parameters.
#[derive(Deserialize)]
struct ImageInfo {
    #[serde(rename = "_image")]
    image: Tile,
}

/// One `pc_filter` call: `buf` holds `width × height × channels` floats (at least).
pub fn filter(
    buf: &mut [f32],
    width: u32,
    height: u32,
    channels: u32,
    format: i32,
    params: &[u8],
) -> i32 {
    let color = match (format >> 16) & 0xff {
        MODE_RGB => true,
        MODE_GRAY => false,
        _ => return ERR_MODE,
    };
    let Ok(p) = serde_json::from_slice::<LiteParams>(params) else {
        return ERR_PARAMS;
    };
    let Ok(info) = serde_json::from_slice::<ImageInfo>(params) else {
        return ERR_PARAMS;
    };
    // The call's own size wins over `_image` (they agree in PhotoCraft 0.24.6).
    let tile = Tile {
        width,
        height,
        ..info.image
    };
    #[cfg(feature = "profile")]
    if let Some(name) = profile::primitive(params) {
        return profile::run_primitive(&name, buf);
    }
    #[cfg(feature = "profile")]
    if let Some(r) = profile::recipe(params) {
        return match lite::render_tile_with(buf, channels as usize, color, &tile, &r, 1.0) {
            Ok(()) => OK,
            Err(_) => ERR_BUFFER,
        };
    }
    match lite::render_tile(buf, channels as usize, color, &tile, &p) {
        Ok(()) => OK,
        Err(LiteError::Buffer) => ERR_BUFFER,
        Err(_) => ERR_PARAMS,
    }
}

/// Cost profiling only (`--features profile`, never installed): a `recipe` parameter runs any stack,
/// so the tests can measure single filters in the interpreter.
#[cfg(feature = "profile")]
mod profile {
    #[derive(serde::Deserialize)]
    struct Recipe {
        recipe: String,
    }

    #[derive(serde::Deserialize)]
    struct Primitive {
        primitive: String,
    }

    pub fn primitive(params: &[u8]) -> Option<String> {
        serde_json::from_slice::<Primitive>(params)
            .ok()
            .map(|p| p.primitive)
    }

    /// One call of a maths primitive per value of `buf`, result stored back (so it is not optimised away).
    pub fn run_primitive(name: &str, buf: &mut [f32]) -> i32 {
        use colorazo_core::space;
        let f: fn(f32) -> f32 = match name {
            "none" => |v| v,
            "powf" => |v| libm::powf(v, 0.8),
            "cbrtf" => libm::cbrtf,
            "expf" => libm::expf,
            "cosf" => libm::cosf,
            "atan2f" => |v| libm::atan2f(v, 0.3),
            "fmod" => |v| (v * 7.0) % 6.0,
            "lin" => space::lin,
            "enc" => space::enc,
            "oklab" => |v| space::oklab([v, 0.5, 0.2])[1],
            "from_oklab" => |v| space::from_oklab([v, 0.05, -0.03])[0],
            "hsv" => |v| space::hsv([v, 0.5, 0.2]).0,
            "fit" => |v| space::fit([v * 1.5, 0.5, -0.1])[0],
            _ => return 9,
        };
        for v in buf.iter_mut() {
            *v = f(*v * 0.999);
        }
        0
    }

    pub fn recipe(params: &[u8]) -> Option<colorazo_core::Settings> {
        let r: Recipe = serde_json::from_slice(params).ok()?;
        colorazo_core::presets::builtin::parse_recipe(&r.recipe).ok()
    }
}

/// The exports PhotoCraft calls. Only in the wasm build.
#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::alloc::{alloc, Layout};

    // A panic aborts (wasm32-unknown-unknown), which PhotoCraft reports as "plug-in trapped".

    #[no_mangle]
    pub extern "C" fn pc_abi_version() -> i32 {
        1
    }

    #[no_mangle]
    pub extern "C" fn pc_manifest() -> i64 {
        // Leaked on purpose: the instance lives for one call.
        let m: &'static mut [u8] = super::manifest().into_bytes().leak();
        ((m.len() as i64) << 32) | (m.as_ptr() as usize as i64)
    }

    #[no_mangle]
    pub extern "C" fn pc_alloc(size: i32) -> i32 {
        let Ok(layout) = Layout::from_size_align(size.max(1) as usize, 16) else {
            return 0;
        };
        // SAFETY: the layout has a non-zero size. Freed when PhotoCraft drops the instance.
        unsafe { alloc(layout) as usize as i32 }
    }

    /// # Safety
    /// `buf` must point to `buf_len` bytes and `params` to `params_len` bytes in this module's memory
    /// (PhotoCraft passes blocks it got from `pc_alloc`).
    #[no_mangle]
    #[allow(clippy::too_many_arguments)]
    pub unsafe extern "C" fn pc_filter(
        buf: *mut f32,
        buf_len: i32,
        width: i32,
        height: i32,
        channels: i32,
        format: i32,
        params: *const u8,
        params_len: i32,
    ) -> i32 {
        if buf.is_null()
            || params.is_null()
            || buf_len < 0
            || params_len < 0
            || width < 0
            || height < 0
            || channels < 0
        {
            return super::ERR_BUFFER;
        }
        let pixels = std::slice::from_raw_parts_mut(buf, buf_len as usize / 4);
        let params = std::slice::from_raw_parts(params, params_len as usize);
        super::filter(
            pixels,
            width as u32,
            height as u32,
            channels as u32,
            format,
            params,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_is_valid_json_with_every_look() {
        let m = manifest();
        assert!(m.len() < 64 * 1024);
        let v: serde_json::Value = serde_json::from_str(&m).unwrap();
        assert_eq!(v["id"], ID);
        assert_eq!(v["name"], NAME);
        assert_eq!(v["overlap"], lite::OVERLAP);
        let looks = v["params"]["look"]["options"].as_array().unwrap();
        assert_eq!(looks.len(), lite::look_choices().len());
        assert_eq!(v["params"]["look"]["default"], "000 Neutral");
        assert_eq!(v["params"]["strength"]["default"], 100.0);
        assert_eq!(v["params"]["warmth"]["min"], -100.0);
        // PhotoCraft's rules for choices: 1–64 non-empty strings without `"` or a line break.
        for (_, spec) in v["params"].as_object().unwrap() {
            if let Some(opts) = spec["options"].as_array() {
                assert!((1..=64).contains(&opts.len()));
                for o in opts {
                    let s = o.as_str().unwrap();
                    assert!(!s.is_empty() && !s.contains(['"', '\n']), "{s}");
                }
            }
        }
        // Parameters appear in dialog order.
        let order: Vec<usize> = ["\"look\"", "\"strength\"", "\"saturation\"", "\"contrast\""]
            .iter()
            .map(|k| m.find(k).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn unsupported_mode_and_bad_params() {
        let mut px = [0.5f32; 4];
        let p =
            br#"{"_image":{"x":0,"y":0,"width":1,"height":1,"canvasWidth":1,"canvasHeight":1}}"#;
        assert_eq!(filter(&mut px, 1, 1, 4, 8 | 1 << 8 | 3 << 16, p), OK);
        assert_eq!(filter(&mut px, 1, 1, 4, 8 | 5 << 16, p), ERR_MODE, "Lab");
        assert_eq!(filter(&mut px, 1, 1, 4, 3 << 16, b"{}"), ERR_PARAMS);
        let bad = br#"{"look":"nope","_image":{"x":0,"y":0,"width":1,"height":1,"canvasWidth":1,"canvasHeight":1}}"#;
        assert_eq!(filter(&mut px, 1, 1, 4, 3 << 16, bad), ERR_PARAMS);
        // A preset that is not plug-in safe (Smart Contrast measures the whole image).
        let unsafe_look = br#"{"look":"001 Clean Pop","_image":{"x":0,"y":0,"width":1,"height":1,"canvasWidth":1,"canvasHeight":1}}"#;
        assert_eq!(filter(&mut px, 1, 1, 4, 3 << 16, unsafe_look), ERR_PARAMS);
        assert_eq!(filter(&mut px, 2, 1, 4, 3 << 16, p), ERR_BUFFER);
    }
}
