//! The "lite" pipeline of the PhotoCraft filter plug-in (BUILD_PLAN §11, the same rules as Silverazo §11.4).
//!
//! PhotoCraft runs a filter plug-in on tiles: each call gets about 1024 × 256 pixels plus a border of
//! [`OVERLAP`] pixels on every side (less at the canvas edge), as interleaved floats holding the values the
//! document stores (sRGB-encoded, which is Colorazo's working space), and the tile's place on the canvas
//! (`_image` in the parameters). Every tile runs in a fresh plug-in instance, so nothing can be measured
//! on the whole image first. Hence:
//!
//! * Only the built-in presets whose filters are all **plug-in safe** are offered ([`plugin_presets`]):
//!   no filter that measures the whole image (`needs_stats`: Smart Contrast, Remove Color Cast), no Haze
//!   Removal, no Skin Smoothing, no Detail Boost with the Large radius.
//! * **Blur sizes are capped** ([`blur_cap`]) so all blurs together reach less than the tile border. Each
//!   blur keeps its normal size unless the total would not fit; then the largest ones shrink first.
//!
//! [`render_tile`] processes one tile in place. A whole image is the special case of one tile that covers
//! the canvas, which is how `colorazo-cli apply --lite` renders, so the plug-in and the CLI agree.
//!
//! The sliders ([`LiteParams`]) start from the preset and adjust it: Strength mixes the result with the
//! original, Dodge & Burn adds that filter (burn = dodge = the slider, its other values at their defaults),
//! and Saturation / Warmth / Contrast add a Global Adjustments filter at the end of the stack. Light
//! Shaping is not offered: it needs surroundings of hundreds of pixels, far more than a tile's border.

use crate::presets::builtin::{self, BuiltinPreset, PRESETS};
use crate::registry::{FilterKind, FilterParams};
use crate::render::{render, RenderCtx};
use crate::settings::detail_boost::Radius;
use crate::settings::{Range, SIGNED_RANGE};
use crate::space::{luma, ImageE};
use crate::stack::{FilterInstance, Settings};
use alloc::string::String;
use alloc::vec::Vec;
use azo_core::blur::gaussian_reach;
use serde::Deserialize;

/// Tile border the plug-in asks PhotoCraft for. As in Silverazo: a wider border costs much more time
/// (tiles are only 256 rows high), 64 px costs 1.7×.
pub const OVERLAP: u32 = 64;

/// Strength of the whole effect over the original layer, %.
pub const STRENGTH_RANGE: Range = Range::new(0.0, 100.0, 100.0);
/// Saturation, warmth and contrast added at the end (Global Adjustments sliders), %.
pub const ADJUST_RANGE: Range = SIGNED_RANGE;
/// Dodge & Burn: burn and dodge strength, % (0 = off).
pub const DODGE_BURN_RANGE: Range = Range::new(0.0, 100.0, 0.0);

/// The plug-in's parameters, as PhotoCraft sends them (missing ones take their defaults).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default)]
pub struct LiteParams {
    /// A plug-in-safe built-in preset, "005 True Color" (number, name or both).
    pub look: String,
    pub strength: f32,
    pub saturation: f32,
    pub warmth: f32,
    pub contrast: f32,
    /// Dodge & Burn strength (0 = off).
    pub dodge_burn: f32,
}

impl Default for LiteParams {
    fn default() -> Self {
        Self {
            look: PRESETS[0].label(),
            strength: STRENGTH_RANGE.default,
            saturation: ADJUST_RANGE.default,
            warmth: ADJUST_RANGE.default,
            contrast: ADJUST_RANGE.default,
            dodge_burn: DODGE_BURN_RANGE.default,
        }
    }
}

/// Why a tile cannot be rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteError {
    /// Unknown preset, or one that is not plug-in safe.
    Look,
    /// The pixel buffer is smaller than width × height × channels.
    Buffer,
}

impl core::fmt::Display for LiteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            LiteError::Look => "unknown or not plug-in safe look",
            LiteError::Buffer => "pixel buffer too small",
        })
    }
}

/// Filters the plug-in can run, by kind (BUILD_PLAN §11): the filter's own `plugin_safe` flag, no
/// whole-image measurements, and no Haze Removal or Skin Smoothing (wide, multi-stage blurs that the
/// tile border would cut down to a different effect).
pub fn kind_is_safe(k: FilterKind) -> bool {
    let info = k.info();
    info.plugin_safe && !info.needs_stats && !matches!(k, FilterKind::Haze | FilterKind::Skin)
}

/// A filter of a stack the plug-in can run: [`kind_is_safe`], and Detail Boost not at the Large radius.
pub fn instance_is_safe(f: &FilterInstance) -> bool {
    match &f.params {
        FilterParams::DetailBoost(p) if p.radius == Radius::Large => false,
        p => kind_is_safe(p.kind()),
    }
}

/// True when every enabled filter of `s` is plug-in safe and nothing has a local adjustment (the plug-in
/// has no controls for those).
pub fn settings_are_safe(s: &Settings) -> bool {
    s.stack
        .iter()
        .filter(|f| f.enabled)
        .all(|f| instance_is_safe(f) && f.active_locals().next().is_none())
}

/// The built-in presets the plug-in offers, in number order.
pub fn plugin_presets() -> Vec<&'static BuiltinPreset> {
    PRESETS
        .iter()
        .filter(|p| p.build().is_ok_and(|s| settings_are_safe(&s)))
        .collect()
}

/// Choices of the `look` parameter: "000 Neutral", … (at most 64: PhotoCraft's limit for a choice).
pub fn look_choices() -> Vec<String> {
    plugin_presets().iter().map(|p| p.label()).collect()
}

impl LiteParams {
    /// The preset's stack with the sliders applied (a Global Adjustments filter at the end).
    pub fn settings(&self) -> Result<Settings, LiteError> {
        let preset = builtin::find(&self.look).ok_or(LiteError::Look)?;
        let mut s = preset.build().map_err(|_| LiteError::Look)?;
        if !settings_are_safe(&s) {
            return Err(LiteError::Look);
        }
        let db = DODGE_BURN_RANGE.clamp(self.dodge_burn);
        if db > 0.0 {
            let p = crate::settings::dodge_burn::Params {
                burn: db,
                dodge: db,
                ..Default::default()
            };
            // As for the sliders below: a full stack leaves no slot (no built-in preset comes close).
            let _ = s.push(FilterParams::DodgeBurn(p));
        }
        let adj = [self.saturation, self.warmth, self.contrast].map(|v| ADJUST_RANGE.clamp(v));
        if adj.iter().any(|&v| v != 0.0) {
            let mut g = crate::settings::global::Params::default();
            [g.saturation, g.warmth, g.contrast] = adj;
            // A full stack (15) already uses every slot: the extra filter then replaces nothing and the
            // sliders have no effect. No built-in preset comes close.
            let _ = s.push(FilterParams::Global(g));
        }
        s.clamp();
        Ok(s)
    }

    /// Strength as a fraction 0..1.
    pub fn mix(&self) -> f32 {
        STRENGTH_RANGE.clamp(self.strength) / 100.0
    }
}

/// Blurs a filter runs one after another (their reaches add up). Most filters have one; these have
/// more (`reach_pct` of each counts all of them).
fn blur_count(k: FilterKind) -> u32 {
    match k {
        FilterKind::Halation | FilterKind::SoftFocus => 3,
        // Dodge & Burn: the spot blur and the soft-selection blur (σ/4). Counting two equal blurs
        // over-estimates its reach, which is the safe side for the cap.
        FilterKind::Infrared | FilterKind::DeepContrast | FilterKind::DodgeBurn => 2,
        _ => 1,
    }
}

/// Every blur of the enabled filters as (count, σ in pixels) on a canvas with short side `short`.
/// `reach_pct` is 2σ per blur.
fn blurs(s: &Settings, short: f32) -> Vec<(u32, f32)> {
    s.stack
        .iter()
        .filter(|f| f.enabled)
        .filter_map(|f| {
            let r = f.params.reach_pct();
            (r > 0.0).then(|| {
                let n = blur_count(f.kind());
                (n, r / (2.0 * n as f32) * short / 100.0)
            })
        })
        .collect()
}

/// Total reach in pixels of the blurs of `s` on a canvas with short side `short`, with every blur σ
/// at most `cap` (`None` = no cap).
pub fn blur_reach(s: &Settings, short: f32, cap: Option<f32>) -> f32 {
    blurs(s, short)
        .iter()
        .map(|&(n, sigma)| n as f32 * gaussian_reach(cap.map_or(sigma, |c| sigma.min(c))))
        .sum()
}

/// Largest blur σ (px) such that all blurs together reach at most `overlap − 2` pixels, or `None` when
/// the uncapped blurs already fit.
pub fn blur_cap(s: &Settings, short: f32, overlap: u32) -> Option<f32> {
    let budget = overlap.saturating_sub(2) as f32;
    if blur_reach(s, short, None) <= budget {
        return None;
    }
    let hi0 = blurs(s, short).iter().map(|b| b.1).fold(0.0, f32::max);
    let (mut lo, mut hi) = (0.0f32, hi0);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if blur_reach(s, short, Some(mid)) <= budget {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(lo)
}

/// Where a tile sits: the `_image` object PhotoCraft adds to the parameters. `x`, `y` can be negative
/// (the border reaches past the canvas edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tile {
    pub x: i64,
    pub y: i64,
    pub width: u32,
    pub height: u32,
    pub canvas_width: u32,
    pub canvas_height: u32,
    /// Border on every side, in pixels (the manifest's `overlap`). The blur cap depends on it, so a
    /// whole-image render must use the plug-in's value to match the plug-in.
    #[serde(default = "default_overlap")]
    pub overlap: u32,
}

fn default_overlap() -> u32 {
    OVERLAP
}

impl Tile {
    /// One tile covering a whole `w × h` image, blurs capped as for the plug-in's [`OVERLAP`].
    pub fn whole(w: u32, h: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width: w,
            height: h,
            canvas_width: w,
            canvas_height: h,
            overlap: OVERLAP,
        }
    }
}

/// Renders one tile in place. `buf` holds `tile.width × tile.height` pixels of `channels` interleaved
/// floats (the stored, encoded values, 0..1); `color` = RGB (channels 0..3), otherwise gray (channel 0,
/// processed as a gray RGB pixel, written back as its luma). Further channels (alpha) are kept. Only the
/// part of the tile on the canvas is processed.
pub fn render_tile(
    buf: &mut [f32],
    channels: usize,
    color: bool,
    tile: &Tile,
    p: &LiteParams,
) -> Result<(), LiteError> {
    render_tile_with(buf, channels, color, tile, &p.settings()?, p.mix())
}

/// [`render_tile`] for any stack `s` and strength `k` (0..1). The plug-in only passes the stacks of
/// [`LiteParams::settings`]; its cost-profiling build also passes single filters.
pub fn render_tile_with(
    buf: &mut [f32],
    channels: usize,
    color: bool,
    tile: &Tile,
    s: &Settings,
    k: f32,
) -> Result<(), LiteError> {
    let (tw, th) = (tile.width as usize, tile.height as usize);
    if channels == 0 || (color && channels < 3) || buf.len() < tw * th * channels {
        return Err(LiteError::Buffer);
    }
    // The tile's part on the canvas, in tile coordinates.
    let (cw, ch) = (tile.canvas_width as i64, tile.canvas_height as i64);
    let x0 = (-tile.x).clamp(0, tw as i64) as usize;
    let y0 = (-tile.y).clamp(0, th as i64) as usize;
    let x1 = (cw - tile.x).clamp(x0 as i64, tw as i64) as usize;
    let y1 = (ch - tile.y).clamp(y0 as i64, th as i64) as usize;
    let (w, h) = (x1 - x0, y1 - y0);
    if w == 0 || h == 0 {
        return Ok(());
    }
    let at = |x: usize, y: usize| ((y0 + y) * tw + x0 + x) * channels;

    let mut src = ImageE::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let i = at(x, y);
            let px = if color {
                [buf[i], buf[i + 1], buf[i + 2]]
            } else {
                [buf[i]; 3]
            };
            src.data[y * w + x] = px.map(|v| v.clamp(0.0, 1.0));
        }
    }

    let short = tile.canvas_width.min(tile.canvas_height) as f32;
    let mut ctx = RenderCtx {
        origin: [(tile.x + x0 as i64) as u32, (tile.y + y0 as i64) as u32],
        canvas: Some([tile.canvas_width, tile.canvas_height]),
        max_blur_px: blur_cap(s, short, tile.overlap),
        ..RenderCtx::default()
    };
    let out = render(&src, s, &mut ctx);

    // Exact at k = 0 (original) and k = 1 (result).
    let blend = |old: f32, new: f32| old * (1.0 - k) + new * k;
    for y in 0..h {
        for x in 0..w {
            let i = at(x, y);
            let px = out.data[y * w + x];
            if color {
                for c in 0..3 {
                    buf[i + c] = blend(buf[i + c], px[c]);
                }
            } else {
                buf[i] = blend(buf[i], luma(px));
            }
        }
    }
    Ok(())
}

/// Renders a whole image the way the plug-in does (one tile covering the canvas).
pub fn render_whole(img: &ImageE, p: &LiteParams) -> Result<ImageE, LiteError> {
    let mut buf: Vec<f32> = img.data.iter().flatten().copied().collect();
    render_tile(&mut buf, 3, true, &Tile::whole(img.w, img.h), p)?;
    let mut out = ImageE::new(img.w, img.h);
    for (o, c) in out.data.iter_mut().zip(buf.as_chunks::<3>().0) {
        *o = [c[0], c[1], c[2]];
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::photo;

    fn params(look: &str) -> LiteParams {
        LiteParams {
            look: look.into(),
            ..LiteParams::default()
        }
    }

    /// Acceptance (phase 9): the plug-in's look list. Every listed preset builds and is safe; the unsafe
    /// ones are left out; PhotoCraft's choice limit holds.
    #[test]
    fn plugin_look_list() {
        let looks = look_choices();
        let safe = PRESETS
            .iter()
            .filter(|p| settings_are_safe(&p.build().unwrap()))
            .count();
        assert_eq!(looks.len(), safe);
        assert!((1..=64).contains(&looks.len()), "{}", looks.len());
        assert_eq!(looks[0], "000 Neutral");
        // "001 Clean Pop" uses Smart Contrast (measures the whole image).
        assert!(!looks.iter().any(|l| l.starts_with("001 ")));
        assert_eq!(params("001").settings(), Err(LiteError::Look));
        for l in &looks {
            assert!(params(l).settings().is_ok(), "{l}");
        }
        // The count is fixed by the preset table: a change there must be a decision.
        assert_eq!(looks.len(), EXPECTED_LOOKS, "{looks:#?}");
    }

    /// How many of the 40 built-in presets the plug-in offers (see `plugin_look_list`).
    const EXPECTED_LOOKS: usize = 35;

    #[test]
    fn neutral_and_zero_strength_change_nothing() {
        let img = photo(40, 30);
        assert_eq!(render_whole(&img, &params("000")).unwrap(), img);
        let mut p = params(&look_choices()[1]);
        p.strength = 0.0;
        assert_eq!(render_whole(&img, &p).unwrap(), img);
    }

    #[test]
    fn dodge_burn_slider_adds_the_filter_and_fits_the_border() {
        let mut p = params("014");
        let n = p.settings().unwrap().stack.len();
        p.dodge_burn = 60.0;
        let s = p.settings().unwrap();
        assert_eq!(s.stack.len(), n + 1);
        let FilterParams::DodgeBurn(db) = &s.stack[n].params else {
            panic!("Dodge & Burn expected last");
        };
        assert_eq!((db.burn, db.dodge), (60.0, 60.0));
        // On a large canvas its blurs are capped; the real reach (2σ + 2σ/4) still fits the border.
        let short = 4000.0;
        let cap = blur_cap(&s, short, OVERLAP).expect("capped on a large canvas");
        let sigma = (db.size * short / 100.0).min(cap);
        assert!(
            gaussian_reach(sigma) + gaussian_reach(sigma / 4.0) <= blur_reach(&s, short, Some(cap)),
            "Dodge & Burn reach counted too small"
        );
    }

    #[test]
    fn sliders_add_a_global_adjustments_filter() {
        let mut p = params("000");
        assert!(p.settings().unwrap().stack.is_empty());
        p.saturation = 30.0;
        let s = p.settings().unwrap();
        assert_eq!(s.stack.len(), 1);
        assert_eq!(s.stack[0].kind(), FilterKind::Global);
        let img = photo(40, 30);
        assert_ne!(render_whole(&img, &p).unwrap(), img);
    }

    /// Acceptance (phase 9): tiles with PhotoCraft's border give exactly the whole-image result.
    #[test]
    fn tiles_match_the_whole_image() {
        let (w, h) = (300u32, 200u32);
        let img = photo(w, h);
        let with_db = ["000", "014", "030"].map(|l| (l.to_string(), 70.0));
        let cases = look_choices().into_iter().map(|l| (l, 0.0)).chain(with_db);
        for (look, db) in cases {
            let p = LiteParams {
                dodge_burn: db,
                ..params(&look)
            };
            let whole = render_whole(&img, &p).unwrap();
            let (tw, th, o) = (128i64, 64i64, OVERLAP as i64);
            let mut ty = 0;
            while ty < h as i64 {
                let mut tx = 0;
                while tx < w as i64 {
                    // The tile with its border, as PhotoCraft cuts it (clipped at the canvas edge).
                    let (x0, y0) = ((tx - o).max(0), (ty - o).max(0));
                    let x1 = (tx + tw + o).min(w as i64);
                    let y1 = (ty + th + o).min(h as i64);
                    let (bw, bh) = ((x1 - x0) as usize, (y1 - y0) as usize);
                    let mut buf = Vec::with_capacity(bw * bh * 4);
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let px = img.data[(y * w as i64 + x) as usize];
                            buf.extend_from_slice(&[px[0], px[1], px[2], 0.5]);
                        }
                    }
                    let tile = Tile {
                        x: x0,
                        y: y0,
                        width: bw as u32,
                        height: bh as u32,
                        canvas_width: w,
                        canvas_height: h,
                        overlap: OVERLAP,
                    };
                    render_tile(&mut buf, 4, true, &tile, &p).unwrap();
                    for y in ty..(ty + th).min(h as i64) {
                        for x in tx..(tx + tw).min(w as i64) {
                            let j = (((y - y0) as usize) * bw + (x - x0) as usize) * 4;
                            let want = whole.data[(y * w as i64 + x) as usize];
                            for c in 0..3 {
                                assert!(
                                    (buf[j + c] - want[c]).abs() <= 1e-5,
                                    "{look} at ({x}, {y}): {} vs {}",
                                    buf[j + c],
                                    want[c]
                                );
                            }
                            assert_eq!(buf[j + 3], 0.5, "alpha kept");
                        }
                    }
                    tx += tw;
                }
                ty += th;
            }
        }
    }

    #[test]
    fn blur_cap_keeps_the_reach_inside_the_border() {
        for look in look_choices() {
            let s = params(&look).settings().unwrap();
            for short in [500.0, 4000.0] {
                let cap = blur_cap(&s, short, OVERLAP);
                assert!(
                    blur_reach(&s, short, cap) <= (OVERLAP - 2) as f32 + 0.01,
                    "{look} {short}"
                );
            }
        }
    }

    #[test]
    fn gray_tiles_get_the_luma_and_bad_buffers_fail() {
        let p = params(&look_choices()[1]);
        let mut gray = [0.3f32, 0.6];
        render_tile(&mut gray, 1, false, &Tile::whole(2, 1), &p).unwrap();
        assert!(gray.iter().all(|v| (0.0..=1.0).contains(v)));
        let mut small = [0.5f32; 5];
        assert_eq!(
            render_tile(&mut small, 3, true, &Tile::whole(2, 1), &p),
            Err(LiteError::Buffer)
        );
    }
}
