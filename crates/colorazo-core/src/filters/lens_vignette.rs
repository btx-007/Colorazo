//! Lens Vignette · `lens_vignette` (BUILD_PLAN §6.61, guide p.326). No blend menu.
//!
//! In linear light: the natural lens fall-off `f = cos⁴(atan(ρ·k))`, ρ = distance from the centre (1 at the
//! corners; the shape slider goes from a circle to a rectangle as in the shared vignette), `k = 2.0 − 1.4·size`;
//! `out = p·(1 + ta·(1 − f)·1.5)`; a positive amount brightens.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::lens_vignette::Params;
use crate::space::{enc3, fit, lin3, map_indexed, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "lens_vignette",
    name: "Lens Vignette",
    name_key: "filter.lens_vignette",
    page: 326,
    blend_allowed: false,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Classic", "Strong", "Light Edge"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params { amount: -70.0, ..d },
        2 => Params { amount: 30.0, ..d },
        _ => return None,
    })
}

/// The lens fall-off at normalised distance `rho`.
#[inline]
pub fn falloff(rho: f32, k: f32) -> f32 {
    // cos⁴(atan x) = 1 / (1 + x²)²: no trigonometry needed.
    let x = rho * k;
    let c2 = 1.0 / (1.0 + x * x);
    c2 * c2
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ta = p.amount / 100.0;
    if ta == 0.0 {
        return img.clone();
    }
    let cv = &ctx.canvas;
    let n = 2.0 + 0.1 * p.shape;
    let ar = cv.h / cv.w.max(1.0);
    let corner = libm::powf(1.0 + libm::powf(ar, n), 1.0 / n);
    let k = 2.0 - 1.4 * p.size / 100.0;
    let w = img.w as usize;
    // `|u|^n` depends only on the column and `|v|^n` only on the row: computed once each.
    let un: alloc::vec::Vec<f32> = (0..w)
        .map(|x| libm::powf(((cv.x(x) / cv.w - p.center[0]) * 2.0).abs(), n))
        .collect();
    let vn: alloc::vec::Vec<f32> = (0..img.h as usize)
        .map(|y| libm::powf(((cv.y(y) / cv.h - p.center[1]) * 2.0 * ar).abs(), n))
        .collect();
    let root = crate::space::PowP::new(1.0 / n);
    let mut out = img.clone();
    map_indexed(&mut out, |i, px| {
        let rho = root.at(un[i % w] + vn[i / w]) / corner;
        let g = 1.0 + ta * (1.0 - falloff(rho, k)) * 1.5;
        fit(enc3(lin3(px).map(|c| (c * g).clamp(0.0, 1.0))))
    });
    out
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(_p: &Params) -> f32 {
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            amount: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::LensVignette(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::LensVignette);
    }

    #[test]
    fn darkens_corners_more_than_the_centre() {
        let img = flat(80, 60, [0.6, 0.6, 0.6]);
        let out = run(&FilterKind::LensVignette.look(1).unwrap(), &img);
        let (c, e) = (out.data[30 * 80 + 40][0], out.data[0][0]);
        assert!(e < c && c > 0.55, "{c} {e}");
        let light = run(&FilterKind::LensVignette.look(2).unwrap(), &img);
        assert!(light.data[0][0] > 0.6);
    }
}
