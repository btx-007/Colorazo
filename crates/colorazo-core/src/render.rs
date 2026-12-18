//! Runs the filter stack (BUILD_PLAN §5.1, §7.3).
//!
//! ```text
//! cur = src
//! for f in stack where f.enabled:
//!     fx   = apply(f, cur)                                  // fit() applied
//!     b    = f.blend_allowed ? blend(cur, fx, f.blend) : fx
//!     α(x) = f.mix/100 · opacity_field(f, x)                // no locals ⇒ f.opacity/100
//!     cur  = lerp(cur, b, α(x))
//! return clamp01(cur)
//! ```
//!
//! Exactness: a filter at mix 0 / opacity 0 is skipped; Normal at α = 1 takes the filter result as is; an
//! empty stack returns the source unchanged, so an opened-and-saved image stays bit-identical.

use crate::cache::StackCache;
use crate::filters::FilterCtx;
use crate::registry::FilterParams;
use crate::space::{clamp3, to_linear, ImageE};
use crate::stack::{FilterInstance, Settings};
use crate::stats::{prefix_keys, StatsStore};
use alloc::vec::Vec;
use azo_core::filters::basic::Radii;
use azo_core::filters::Canvas;
use azo_core::image::{GrayF32, ImageF32, Region};
use azo_core::local::mask::{adjustment_mask, MaskSource, RefColor};
use azo_core::math::{ceilf, clamp01};
use azo_core::settings::LocalShape;

/// Everything a render needs besides the image and the settings, and what it measured.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderCtx {
    /// Render pixels per full-resolution pixel (1 at full size, < 1 on the proxy).
    pub scale: f32,
    /// Offset of this render on the canvas, in render pixels (tiles; 0 for a whole image).
    pub origin: [u32; 2],
    /// Canvas size in render pixels; `None` = the size of the image being rendered.
    pub canvas: Option<[u32; 2]>,
    /// Extra seed mixed into every noise (0 by default).
    pub seed: u32,
    /// Largest blur in pixels (the plug-in, whose tiles have a fixed border); `None` = no limit.
    pub max_blur_px: Option<f32>,
    /// Whole-image measurements by stack prefix (§5.1), measured once on the proxy and reused.
    pub stats: StatsStore,
    /// Reference colours of local adjustments, measured once and reused by tiles and the full render.
    pub local_refs: Vec<RefColor>,
}

impl Default for RenderCtx {
    fn default() -> Self {
        Self {
            scale: 1.0,
            origin: [0, 0],
            canvas: None,
            seed: 0,
            max_blur_px: None,
            stats: StatsStore::default(),
            local_refs: Vec::new(),
        }
    }
}

impl RenderCtx {
    /// Context for a proxy that is `proxy_w / full_w` of the full image.
    pub fn proxy(proxy_w: u32, full_w: u32) -> Self {
        Self {
            scale: if full_w == 0 {
                1.0
            } else {
                proxy_w as f32 / full_w as f32
            },
            ..Self::default()
        }
    }

    /// The same measurements, for rendering the full-resolution image.
    pub fn for_full_res(&self) -> Self {
        Self {
            scale: 1.0,
            origin: [0, 0],
            canvas: None,
            ..self.clone()
        }
    }

    pub fn canvas_short(&self) -> Option<f32> {
        self.canvas.map(|[w, h]| w.min(h) as f32)
    }

    /// Where an image of `w × h` render pixels sits on the canvas.
    pub fn canvas_for(&self, w: u32, h: u32) -> Canvas {
        let [cw, ch] = self.canvas.unwrap_or([w, h]);
        Canvas {
            w: cw as f32,
            h: ch as f32,
            ox: self.origin[0],
            oy: self.origin[1],
        }
    }

    /// The context of filter `f` for an image of `w × h`.
    pub fn filter_ctx(&self, f: &FilterInstance, w: u32, h: u32) -> FilterCtx {
        FilterCtx {
            canvas: self.canvas_for(w, h),
            radii: Radii {
                short: self.canvas_short(),
                max_px: self.max_blur_px,
            },
            scale: self.scale,
            seed: self.seed ^ f.uid.wrapping_mul(0x9E37_79B9),
        }
    }
}

/// Renders the stack. Measurements a filter makes (stats, local reference colours) are stored in `ctx`.
pub fn render(src: &ImageE, s: &Settings, ctx: &mut RenderCtx) -> ImageE {
    run(src, s, ctx, 0, src.clone(), |_, _| {})
}

/// Renders the stack starting at filter `start` from `cur` (the output of filter `start − 1`), calling
/// `step(i, out)` after every filter `i`.
pub(crate) fn run(
    src: &ImageE,
    s: &Settings,
    ctx: &mut RenderCtx,
    start: usize,
    mut cur: ImageE,
    mut step: impl FnMut(usize, &ImageE),
) -> ImageE {
    let keys = prefix_keys(&s.stack);
    // The masks of local adjustments look at the source in linear light; converted once, when needed.
    let mut src_lin: Option<ImageF32> = None;
    for (i, f) in s.stack.iter().enumerate().skip(start) {
        if f.enabled {
            cur = apply_one(src, &mut src_lin, f, keys[i], cur, ctx);
        }
        step(i, &cur);
    }
    ctx.stats.retain(&keys);
    if start == 0 && s.is_neutral() {
        return cur;
    }
    azo_core::par::for_each_chunk_mut(&mut cur.data, |_, chunk| {
        for p in chunk {
            *p = clamp3(*p);
        }
    });
    cur
}

/// One filter: apply, blend, mix with the opacity field.
fn apply_one(
    src: &ImageE,
    src_lin: &mut Option<ImageF32>,
    f: &FilterInstance,
    key: u64,
    cur: ImageE,
    ctx: &mut RenderCtx,
) -> ImageE {
    let mix = f.mix / 100.0;
    let field = if f.active_locals().next().is_some() && src.w == cur.w && src.h == cur.h {
        let lin = src_lin.get_or_insert_with(|| to_linear(src));
        Some(opacity_field(f, lin, ctx))
    } else {
        None
    };
    let global_alpha = mix * f.opacity / 100.0;
    let all_zero = match &field {
        None => global_alpha <= 0.0,
        Some(m) => mix <= 0.0 || m.data.iter().all(|&v| v <= 0.0),
    };
    if all_zero {
        return cur;
    }
    let fctx = ctx.filter_ctx(f, cur.w, cur.h);
    let stats = match ctx.stats.get(key) {
        Some(st) => Some(st.clone()),
        None => {
            let st = f.params.measure(&cur, &fctx);
            if let Some(st) = &st {
                ctx.stats.insert(key, st.clone());
            }
            st
        }
    };
    let fx = f.params.apply(&cur, &fctx, stats.as_ref());
    let normal = !f.kind().info().blend_allowed || f.blend == crate::blend::BlendMode::Normal;
    if normal && field.is_none() && global_alpha >= 1.0 {
        return fx;
    }
    let mode = if normal {
        crate::blend::BlendMode::Normal
    } else {
        f.blend
    };
    let mut out = cur;
    crate::space::map_indexed(&mut out, |i, a| {
        let alpha = match &field {
            Some(m) => mix * m.data[i],
            None => global_alpha,
        };
        if alpha <= 0.0 {
            return a;
        }
        let b = mode.pixel(a, fx.data[i]);
        if alpha >= 1.0 {
            return b;
        }
        [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * alpha)
    });
    out
}

/// Per-pixel opacity of filter `f` from its local adjustments (BUILD_PLAN §7.3):
/// `clamp01(o_g + Σ w_i (o_i − o_g) / max(1, Σ w_i))`. `src_lin` = the source in linear light.
pub fn opacity_field(f: &FilterInstance, src_lin: &ImageF32, ctx: &mut RenderCtx) -> GrayF32 {
    let og = f.opacity / 100.0;
    let canvas = ctx.canvas_for(src_lin.w, src_lin.h);
    let mut ms = MaskSource::new(src_lin, canvas);
    let n = src_lin.data.len();
    let mut sum_w = alloc::vec![0.0f32; n];
    let mut sum_wd = alloc::vec![0.0f32; n];
    for adj in f.active_locals() {
        let w = adjustment_mask(adj, &mut ms, &mut ctx.local_refs);
        let d = adj.values.opacity / 100.0 - og;
        for i in 0..n {
            sum_w[i] += w.data[i];
            sum_wd[i] += w.data[i] * d;
        }
    }
    GrayF32 {
        w: src_lin.w,
        h: src_lin.h,
        data: (0..n)
            .map(|i| clamp01(og + sum_wd[i] / sum_w[i].max(1.0)))
            .collect(),
    }
}

/// How far (full-resolution pixels) the blurs of the enabled filters and the feathered masks reach.
/// Reaches add up because the filters run one after another; capped at 100 % of the short side (Light
/// Shaping reaches up to 9 × its area size; before it, 25 % was enough), plus 4 px.
pub fn tile_margin(s: &Settings, short: f32) -> u32 {
    let mut pct = 0.0f32;
    for f in s.stack.iter().filter(|f| f.enabled) {
        pct += f.params.reach_pct();
        pct += f
            .active_locals()
            .map(|a| match &a.shape {
                LocalShape::Polygon { feather, .. } | LocalShape::Ai { feather, .. } => {
                    2.0 * feather / 100.0 * 5.0
                }
                _ => 0.0,
            })
            .fold(0.0, f32::max);
    }
    ceilf(pct.min(100.0) * short / 100.0) as u32 + 4
}

/// Crops a region from an image.
pub fn crop(img: &ImageF32, r: Region) -> ImageF32 {
    let r = r.clip(img.w, img.h);
    let mut out = ImageF32::new(r.w, r.h);
    for y in 0..r.h as usize {
        let at = (r.y as usize + y) * img.w as usize + r.x as usize;
        out.data[y * r.w as usize..(y + 1) * r.w as usize]
            .copy_from_slice(&img.data[at..at + r.w as usize]);
    }
    out
}

/// Renders only `region` of the full-resolution image, the same as that part of a whole render: with
/// [`tile_margin`] of context around it, canvas-based positions and blur radii, and the measurements of
/// `measured` (normally the preview's context after [`RenderCtx::for_full_res`]).
pub fn render_region(full: &ImageE, s: &Settings, measured: &RenderCtx, region: Region) -> ImageE {
    let region = region.clip(full.w, full.h);
    let m = tile_margin(s, full.w.min(full.h) as f32);
    let x0 = region.x.saturating_sub(m);
    let y0 = region.y.saturating_sub(m);
    let x1 = (region.x + region.w + m).min(full.w);
    let y1 = (region.y + region.h + m).min(full.h);
    let padded = Region {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    };
    let mut ctx = RenderCtx {
        origin: [x0, y0],
        canvas: Some([full.w, full.h]),
        ..measured.for_full_res()
    };
    let out = render(&crop(full, padded), s, &mut ctx);
    crop(
        &out,
        Region {
            x: region.x - x0,
            y: region.y - y0,
            w: region.w,
            h: region.h,
        },
    )
}

/// Renders `full` the way the app exports: measure on a proxy with long edge `proxy_long_edge`, then render
/// the full image with those measurements.
pub fn render_via_proxy(full: &ImageE, s: &Settings, proxy_long_edge: u32) -> ImageE {
    let proxy = full.downscale_to(proxy_long_edge);
    let mut ctx = RenderCtx::proxy(proxy.w, full.w);
    render(&proxy, s, &mut ctx);
    render(full, s, &mut ctx.for_full_res())
}

/// Renders with the preview cache: restarts from the cached output of the last unchanged filter.
pub fn render_cached(
    src: &ImageE,
    source_id: u64,
    s: &Settings,
    ctx: &mut RenderCtx,
    cache: &mut StackCache,
) -> ImageE {
    let keys = prefix_keys(&s.stack);
    let (start, cur) = cache.resume(source_id, &keys, src);
    cache.truncate(start);
    run(src, s, ctx, start, cur, |i, out| cache.push(keys[i], out))
}

/// Convenience for one filter with its own defaults for blend and opacity (tests, the plug-in).
pub fn apply_filter(src: &ImageE, p: &FilterParams) -> ImageE {
    let mut s = Settings::default();
    let _ = s.push(p.clone());
    render(src, &s, &mut RenderCtx::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blend::BlendMode;
    use crate::filters::testing::{max_diff, photo};
    use crate::registry::FilterKind;
    use crate::stack::{LocalAdj, LocalValues};
    use azo_core::settings::LocalShape;

    #[test]
    fn empty_stack_is_bit_identical() {
        let img = photo(33, 21);
        assert_eq!(
            render(&img, &Settings::default(), &mut RenderCtx::default()),
            img
        );
        // Out-of-range input is not clamped by an empty stack either (the file is returned as it was).
        let mut odd = img.clone();
        odd.data[0] = [1.5, -0.2, 0.3];
        assert_eq!(
            render(&odd, &Settings::default(), &mut RenderCtx::default()),
            odd
        );
    }

    #[test]
    fn normal_at_full_mix_is_the_filter_result() {
        let img = photo(40, 30);
        for &k in FilterKind::ALL {
            let p = k.look(0).unwrap();
            let mut s = Settings::default();
            s.push(p.clone()).unwrap();
            let fctx = RenderCtx::default().filter_ctx(&s.stack[0], img.w, img.h);
            let st = p.measure(&img, &fctx);
            let fx = p.apply(&img, &fctx, st.as_ref());
            let mut want = fx.clone();
            want.data.iter_mut().for_each(|v| *v = clamp3(*v));
            assert_eq!(apply_filter(&img, &p), want, "{k:?}");
        }
    }

    #[test]
    fn mix_and_opacity_interpolate() {
        let img = photo(40, 30);
        let mut s = Settings::default();
        s.add_look(FilterKind::Global, 1).unwrap();
        let full = render(&img, &s, &mut RenderCtx::default());
        s.stack[0].mix = 50.0;
        let half = render(&img, &s, &mut RenderCtx::default());
        for i in 0..img.data.len() {
            for c in 0..3 {
                let want = (img.data[i][c] + full.data[i][c]) / 2.0;
                assert!((half.data[i][c] - want).abs() < 1e-6);
            }
        }
        s.stack[0].mix = 100.0;
        s.stack[0].opacity = 0.0;
        assert_eq!(render(&img, &s, &mut RenderCtx::default()), img);
        s.stack[0].opacity = 100.0;
        s.stack[0].enabled = false;
        assert_eq!(render(&img, &s, &mut RenderCtx::default()), img);
    }

    #[test]
    fn blend_modes_use_input_and_result() {
        let img = photo(40, 30);
        let mut s = Settings::default();
        s.add_look(FilterKind::Global, 1).unwrap();
        let fx = render(&img, &s, &mut RenderCtx::default());
        s.stack[0].blend = BlendMode::Multiply;
        let out = render(&img, &s, &mut RenderCtx::default());
        for i in 0..img.data.len() {
            for c in 0..3 {
                assert!((out.data[i][c] - img.data[i][c] * fx.data[i][c]).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn local_point_limits_the_filter() {
        let img = photo(60, 40);
        let mut s = Settings::default();
        s.add_look(FilterKind::Global, 1).unwrap();
        let full = render(&img, &s, &mut RenderCtx::default());
        // Global opacity 0, a point with Op 100 in the left part: the filter shows only there.
        let f = &mut s.stack[0];
        f.opacity = 0.0;
        let mut adj = LocalAdj::new("p".into(), LocalShape::point([0.2, 0.5]));
        adj.values = LocalValues { opacity: 100.0 };
        // Broadest selectivity: the point acts on every colour near it.
        adj.luminance = 100.0;
        adj.chroma = 100.0;
        if let LocalShape::Point { size, .. } = &mut adj.shape {
            *size = 20.0;
        }
        f.locals.push(adj);
        let out = render(&img, &s, &mut RenderCtx::default());
        let at = |x: usize, y: usize| y * 60 + x;
        // The point centre: weight 1 up to the colour similarity of the pixel to its 3×3 mean.
        let near = |a: [f32; 3], b: [f32; 3]| {
            assert!((0..3).all(|c| (a[c] - b[c]).abs() < 2e-3), "{a:?} vs {b:?}")
        };
        near(out.data[at(12, 20)], full.data[at(12, 20)]);
        assert_eq!(out.data[at(55, 20)], img.data[at(55, 20)]);
        // A neutral point (Op 0) on a filter at 100 % protects its area.
        let f = &mut s.stack[0];
        f.opacity = 100.0;
        f.locals[0].values.opacity = 0.0;
        let out = render(&img, &s, &mut RenderCtx::default());
        near(out.data[at(12, 20)], img.data[at(12, 20)]);
        assert_eq!(out.data[at(55, 20)], full.data[at(55, 20)]);
    }

    /// Phase 7 acceptance: a neutral point fully overlapping an Op-100 point halves it (the weights are
    /// normalised by `max(1, Σ w)`), and the master checkbox switches the adjustments off.
    #[test]
    fn neutral_point_over_a_full_point_halves_it() {
        let img = photo(60, 40);
        let mut s = Settings::default();
        s.add_look(FilterKind::Global, 1).unwrap();
        let point = |op: f32| {
            let mut a = LocalAdj::new("p".into(), LocalShape::point([0.5, 0.5]));
            a.values = LocalValues { opacity: op };
            a.luminance = 100.0;
            a.chroma = 100.0;
            if let LocalShape::Point { size, .. } = &mut a.shape {
                *size = 30.0;
            }
            a
        };
        let f = &mut s.stack[0];
        f.opacity = 0.0;
        f.locals.push(point(100.0));
        let lin = to_linear(&img);
        let one = opacity_field(&s.stack[0], &lin, &mut RenderCtx::default());
        s.stack[0].locals.push(point(0.0));
        let two = opacity_field(&s.stack[0], &lin, &mut RenderCtx::default());
        let c = 20 * 60 + 30;
        assert!(
            one.data[c] > 0.95,
            "full point at its centre: {}",
            one.data[c]
        );
        assert!((two.data[c] - 0.5).abs() < 0.02, "halved: {}", two.data[c]);
        // Away from the centre (Σ w < 1) the neutral point still lowers the field.
        for i in 0..one.data.len() {
            assert!(two.data[i] <= one.data[i] + 1e-6);
        }
        // Master checkbox off: no field, the global opacity (0) rules.
        let full = render(&img, &s, &mut RenderCtx::default());
        s.stack[0].locals_enabled = false;
        let off = render(&img, &s, &mut RenderCtx::default());
        assert_eq!(off.data, img.data);
        assert_ne!(full.data, img.data);
    }

    /// Tiled render == whole render for every wired filter (BUILD_PLAN §12 phase 1).
    #[test]
    fn tiles_match_the_whole_render() {
        let img = photo(150, 110);
        let regions = [
            Region {
                x: 0,
                y: 0,
                w: 50,
                h: 40,
            },
            Region {
                x: 50,
                y: 30,
                w: 60,
                h: 45,
            },
            Region {
                x: 100,
                y: 70,
                w: 50,
                h: 40,
            },
        ];
        for &k in FilterKind::ALL {
            for n in 0..k.info().looks.len() {
                let mut s = Settings::default();
                s.add_look(k, n).unwrap();
                let mut ctx = RenderCtx::default();
                let whole = render(&img, &s, &mut ctx);
                for r in regions {
                    let part = render_region(&img, &s, &ctx, r);
                    let d = max_diff(&part, &crop(&whole, r));
                    // Blurs are truncated at 2σ of their tails: well under one 8-bit step.
                    let blurs = s.stack[0].params.reach_pct() > 0.0;
                    let tol = if blurs { 1.0 / 255.0 } else { 0.0 };
                    assert!(d <= tol, "{k:?} look {n} {r:?}: {d}");
                }
            }
        }
    }

    #[test]
    fn stack_of_filters_tiles_too() {
        let img = photo(120, 90);
        let mut s = Settings::default();
        for k in [
            FilterKind::Haze,
            FilterKind::Global,
            FilterKind::Hsl,
            FilterKind::FilmGrain,
            FilterKind::Vignette,
            FilterKind::Borders,
        ] {
            s.add(k).unwrap();
        }
        s.stack[2].blend = BlendMode::SoftLight;
        s.stack[2].mix = 70.0;
        let mut ctx = RenderCtx::default();
        let whole = render(&img, &s, &mut ctx);
        let r = Region {
            x: 30,
            y: 20,
            w: 50,
            h: 40,
        };
        let d = max_diff(&render_region(&img, &s, &ctx, r), &crop(&whole, r));
        assert!(d < 1.0 / 255.0, "{d}");
    }

    #[test]
    fn proxy_measurements_are_reused() {
        let img = photo(160, 120);
        let mut s = Settings::default();
        s.add(FilterKind::Haze).unwrap();
        let mut ctx = RenderCtx::proxy(80, 160);
        render(&img.downscale_to(80), &s, &mut ctx);
        assert_eq!(ctx.stats.len(), 1);
        let full = render(&img, &s, &mut ctx.for_full_res());
        let r = Region {
            x: 40,
            y: 30,
            w: 60,
            h: 50,
        };
        let part = render_region(&img, &s, &ctx, r);
        assert!(max_diff(&part, &crop(&full, r)) < 1.0 / 255.0);
    }
}
