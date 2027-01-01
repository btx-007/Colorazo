//! One module per filter (BUILD_PLAN §6). Each exports:
//!
//! * `INFO`: a [`FilterInfo`](crate::registry::FilterInfo) (id, name, flags, look names);
//! * `look(n) -> Option<Params>`: the values of look `n` (0-based; look 01 = the factory default);
//! * `apply(img, p, ctx, stats) -> ImageE`: the filter itself, in the working space, ending with `fit`;
//! * `measure(img, p, ctx) -> Option<Stats>`: whole-image numbers to measure on the proxy (or `None`);
//! * `reach_pct(p) -> f32`: how far its blurs reach, in % of the short side (tile margins);
//!
//! plus its own tests. The `Params` structs live in [`crate::settings`].

pub mod auto_enhance;
pub mod autumn;
pub mod bicolor;
pub mod bicolor_custom;
pub mod bleach_bypass;
pub mod blur_vignette;
pub mod borders;
pub mod bw;
pub mod center_light;
pub mod color_contrast;
pub mod color_grading;
pub mod color_overlay;
pub mod colorize;
pub mod cross_process;
pub mod curves;
pub mod deep_contrast;
pub mod detail_boost;
pub mod dodge_burn;
pub mod duotone;
pub mod film_early;
pub mod film_faded;
pub mod film_grain;
pub mod film_look;
pub mod film_modern;
pub mod film_toy;
pub mod fog;
pub mod foliage;
pub mod global;
pub mod grad_color;
pub mod grad_custom;
pub mod grad_fog;
pub mod grad_nd;
pub mod grain_profiles;
pub mod halation;
pub mod haze;
pub mod high_key;
pub mod hsl;
pub mod infrared;
pub mod instant_transfer;
pub mod lens_vignette;
pub mod light_balance;
pub mod light_shaping;
pub mod low_key;
pub mod muted_morning;
pub mod night;
pub mod old_photo;
pub mod paper_ink;
pub mod paper_toner;
pub mod pastel;
pub mod polarizer;
pub mod portrait_glow;
pub mod pure_contrast;
pub mod reflector;
pub mod remove_cast;
pub mod selective_tones;
pub mod shapes;
pub mod skin;
pub mod skylight;
pub mod smart_contrast;
pub mod soft_focus;
pub mod solarize;
pub mod style_toner;
pub mod sunlight;
pub mod texture_contrast;
pub mod vibrance_warmth;
pub mod vignette;
pub mod white_balance;
pub mod white_cleaner;

use crate::space::{fit, from_oklab, merge_l, split_oklab, ImageE};
use azo_core::filters::basic::Radii;
use azo_core::filters::grain::{self, GrainLayer};
use azo_core::filters::Canvas;
use azo_core::image::{GrayF32, ImageF32};

/// What a filter needs to know about the render it is part of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterCtx {
    /// Where the image sits on the full canvas (tiles; position-based effects use it).
    pub canvas: Canvas,
    /// How blur radii in % of the short side become pixels.
    pub radii: Radii,
    /// Render pixels per full-resolution pixel (1 at full size, < 1 on the proxy).
    pub scale: f32,
    /// Noise seed of this filter instance (render seed mixed with the instance uid).
    pub seed: u32,
}

impl FilterCtx {
    /// A whole image of `w × h` at full resolution.
    pub fn whole(w: u32, h: u32) -> Self {
        Self {
            canvas: Canvas::whole(w, h),
            radii: Radii::default(),
            scale: 1.0,
            seed: 0,
        }
    }

    /// Short side of the canvas in render pixels, when rendering a part of it (tiles).
    pub fn canvas_short(&self) -> Option<f32> {
        self.radii.short
    }
}

/// Runs a tone tool on Oklab `L` and puts the result back with hue and chroma kept (BUILD_PLAN §3).
/// Pixels whose `L` did not change keep their exact value.
pub fn on_l(img: &ImageE, f: impl FnOnce(&mut GrayF32)) -> ImageE {
    let (l0, ab) = split_oklab(img);
    let mut l = l0.clone();
    f(&mut l);
    merge_l(img, &l0, &l, &ab)
}

/// Recomposes an image from Oklab `L` and `a, b` planes (every pixel fitted).
pub fn compose(img: &ImageE, l: &GrayF32, ab: &[[f32; 2]]) -> ImageE {
    let mut out = img.clone();
    crate::space::map_indexed(&mut out, |i, _| {
        let [a, b] = ab[i];
        fit(from_oklab([l.data[i], a, b]))
    });
    out
}

/// Saturation slider: `sat(p, 1 + v/100)` per pixel, fitted. 0 leaves the image untouched.
pub fn saturate(img: ImageE, v: f32) -> ImageE {
    if v == 0.0 {
        return img;
    }
    let k = 1.0 + v / 100.0;
    crate::space::map_image(&img, |p| fit(crate::space::sat(p, k)))
}

/// Brightness slider: the shared brightness curve on Oklab L. 0 leaves the image untouched.
pub fn brighten(img: ImageE, v: f32) -> ImageE {
    if v == 0.0 {
        return img;
    }
    on_l(&img, |l| {
        azo_core::filters::basic::brightness(l, &azo_core::local::field::Field::constant(v / 100.0))
    })
}

/// Contrast slider on Oklab L: the shared contrast curve around mid-grey (pivot 0.5).
pub fn contrast_l(l: &mut GrayF32, v: f32) {
    azo_core::filters::basic::contrast(l, &azo_core::local::field::Field::constant(v / 100.0), 0.5);
}

/// The shared structure with a free blur radius (`azo_core::filters::basic::structure_at`):
/// `L += clamp(1.5·t·(L − gaussian(L, σ)), ±0.25)`, σ = `sigma_pct` % of the short side.
pub fn structure_at(l: &mut GrayF32, t: f32, sigma_pct: f32, radii: Radii) {
    azo_core::filters::basic::structure_at(
        l,
        &azo_core::local::field::Field::constant(t),
        sigma_pct,
        radii,
    );
}

/// Detail extraction (BUILD_PLAN §6.17): `base = guided_filter(L, r, 0.02)`, `det = L − base`,
/// `L' = 0.5 + (base − 0.5)·(1 − 0.4·t) + (1 + 2·t)·det`. `r_pct` = radius in % of the short side.
pub fn detail(l: &mut GrayF32, t: f32, r_pct: f32, radii: Radii) {
    if t == 0.0 {
        return;
    }
    let r = libm::roundf(radii.px(r_pct, l)).max(1.0) as usize;
    let base = azo_core::blur::guided_filter(l, l, r, 0.02);
    azo_core::par::for_each_chunk_mut(&mut l.data, |start, chunk| {
        for (j, v) in chunk.iter_mut().enumerate() {
            let b = base.data[start + j];
            let det = *v - b;
            *v = (0.5 + (b - 0.5) * (1.0 - 0.4 * t) + (1.0 + 2.0 * t) * det).clamp(0.0, 1.0);
        }
    });
}

/// Gaussian blur of each channel, σ = `sigma_pct` % of the short side (works on encoded or linear values).
pub fn blur_rgb(img: &ImageF32, sigma_pct: f32, radii: Radii) -> ImageF32 {
    let chans = [0, 1, 2].map(|c| {
        let g = crate::space::channel(img, c);
        let s = radii.px(sigma_pct, &g);
        azo_core::blur::gaussian_blur(&g, s)
    });
    let mut out = img.clone();
    for (i, px) in out.data.iter_mut().enumerate() {
        *px = [chans[0].data[i], chans[1].data[i], chans[2].data[i]];
    }
    out
}

/// A gray image as RGB `(g, g, g)`.
pub fn gray3(g: &GrayF32) -> ImageF32 {
    ImageF32 {
        w: g.w,
        h: g.h,
        data: g.data.iter().map(|&v| [v; 3]).collect(),
    }
}

/// Split tint (the film model, BUILD_PLAN §6.20): soft light with `hue_rgb(h_s, 1)` weighted `a_s·wS(L)` and
/// with `hue_rgb(h_h, 1)` weighted `a_h·wH(L)`, `L` = Oklab lightness; amounts 0..1. Encoded in and out.
pub fn split_tint(p: [f32; 3], h_s: f32, a_s: f32, h_h: f32, a_h: f32) -> [f32; 3] {
    use crate::blend::soft_light3;
    use crate::space::{hue_rgb, oklab, w_h, w_s};
    use azo_core::math::lerp;
    let l = oklab(p)[0];
    let mut q = p;
    let ws = a_s * w_s(l);
    if ws > 0.0 {
        let t = soft_light3(q, hue_rgb(h_s, 1.0));
        q = [0, 1, 2].map(|c| lerp(q[c], t[c], ws));
    }
    let wh = a_h * w_h(l);
    if wh > 0.0 {
        let t = soft_light3(q, hue_rgb(h_h, 1.0));
        q = [0, 1, 2].map(|c| lerp(q[c], t[c], wh));
    }
    fit(q)
}

/// Contrast with a different amount per pixel (`amount[i]` as a fraction): the shared contrast curve on L.
pub fn contrast_field(l: &mut GrayF32, amount: GrayF32) {
    let f = azo_core::local::field::Field {
        global: 0.0,
        delta: Some(amount),
    };
    if !f.is_zero() {
        azo_core::filters::basic::contrast(l, &f, 0.5);
    }
}

/// Adds a grain layer to Oklab `L` and, with `chroma > 0`, independent grain of `chroma ×` the layer's
/// amplitude to Oklab a and b. Noise comes from canvas coordinates, so tiles and whole renders agree.
pub fn add_grain(img: &ImageE, layer: &GrainLayer, chroma: f32, ctx: &FilterCtx) -> ImageE {
    let (mut l, mut ab) = split_oklab(img);
    grain::add(&mut l, layer, &ctx.canvas, ctx.scale);
    if chroma > 0.0 {
        let sigma = layer.sigma * ctx.scale;
        let k = chroma * layer.amplitude;
        for (c, salt) in [(0usize, 0xA5A5_0001u32), (1, 0x5A5A_0002)] {
            let n = grain::noise_field(
                img.w,
                img.h,
                &ctx.canvas,
                ctx.scale,
                sigma,
                layer.seed ^ salt,
            );
            for (v, g) in ab.iter_mut().zip(&n.data) {
                v[c] += k * g;
            }
        }
    }
    compose(img, &l, &ab)
}

/// Test images and checks shared by the filter tests (BUILD_PLAN §6.0).
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::registry::FilterParams;
    use azo_core::image::ImageF32;

    /// A colourful test image: hue across, brightness down, a grey strip at the bottom.
    pub fn photo(w: u32, h: u32) -> ImageE {
        let mut img = ImageF32::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let hue = 360.0 * x as f32 / w as f32;
                let v = 0.15 + 0.8 * y as f32 / h as f32;
                let c = crate::space::hue_rgb(hue, 0.7);
                let p = if y > h * 4 / 5 {
                    [x as f32 / w as f32; 3]
                } else {
                    c.map(|c| (c * v * 1.6).clamp(0.0, 1.0))
                };
                img.data[(y * w + x) as usize] = p;
            }
        }
        img
    }

    pub fn flat(w: u32, h: u32, c: [f32; 3]) -> ImageE {
        ImageF32 {
            w,
            h,
            data: alloc::vec![c; (w * h) as usize],
        }
    }

    /// Black, white and the six saturated primaries / secondaries.
    pub fn extremes() -> alloc::vec::Vec<ImageE> {
        [
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
        ]
        .iter()
        .map(|&c| flat(24, 16, c))
        .collect()
    }

    pub fn run(p: &FilterParams, img: &ImageE) -> ImageE {
        let ctx = FilterCtx::whole(img.w, img.h);
        let stats = p.measure(img, &ctx);
        p.apply(img, &ctx, stats.as_ref())
    }

    /// No NaN and everything in 0..1, for every look on black, white and saturated primaries.
    pub fn check_looks_on_extremes(kind: crate::registry::FilterKind) {
        for n in 0..kind.info().looks.len() {
            let p = kind.look(n).unwrap();
            for img in extremes().iter().chain([&photo(40, 30)]) {
                let out = run(&p, img);
                assert_eq!((out.w, out.h), (img.w, img.h));
                for px in &out.data {
                    assert!(
                        px.iter().all(|v| (0.0..=1.0).contains(v)),
                        "{kind:?} look {n}: {px:?}"
                    );
                }
            }
        }
    }

    /// Largest channel difference.
    pub fn max_diff(a: &ImageE, b: &ImageE) -> f32 {
        a.data
            .iter()
            .flatten()
            .zip(b.data.iter().flatten())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f32::max)
    }

    /// Mean of the encoded values of channel `c` (0..2) or the luma (3).
    pub fn mean(img: &ImageE, c: usize) -> f32 {
        let n = img.data.len() as f32;
        img.data
            .iter()
            .map(|p| if c < 3 { p[c] } else { crate::space::luma(*p) })
            .sum::<f32>()
            / n
    }
}
