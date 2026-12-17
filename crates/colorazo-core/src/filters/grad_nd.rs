//! Graduated ND · `grad_nd` (BUILD_PLAN §6.32, guide p.301).
//!
//! In linear light, colour kept: `out = p · 2^(1.5·(tu·G + tl·(1 − G)))`. Brightened pixels that leave the range
//! are fitted toward their luma.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::grad_nd::Params;
use crate::space::{enc3, fit, lin3, map_indexed, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "grad_nd",
    name: "Graduated ND",
    name_key: "filter.grad_nd",
    page: 301,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Darken Sky", "Strong", "Darken Foreground"],
};

/// Stops at ±100 %.
pub const MAX_STOPS: f32 = 1.5;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params { upper: -80.0, ..d },
        2 => Params {
            upper: 0.0,
            lower: -50.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tu, tl) = (p.upper / 100.0, p.lower / 100.0);
    if tu == 0.0 && tl == 0.0 {
        return img.clone();
    }
    let g = p.gradient.gradient(&ctx.canvas);
    let w = img.w as usize;
    let mut out = img.clone();
    map_indexed(&mut out, |i, px| {
        let m = g.at(i % w, i / w);
        let stops = MAX_STOPS * (tu * m + tl * (1.0 - m));
        if stops == 0.0 {
            return px;
        }
        let k = libm::exp2f(stops);
        fit(enc3(lin3(px).map(|v| v * k)))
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
    use crate::space::oklab;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            upper: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::GradNd(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::GradNd);
    }

    /// BUILD_PLAN §12 phase 3: Graduated ND keeps the hue.
    #[test]
    fn keeps_hue() {
        let img = photo(40, 60);
        let out = run(&FilterKind::GradNd.look(1).unwrap(), &img);
        let hue = |q: [f32; 3]| {
            let [_, a, b] = oklab(q);
            libm::atan2f(b, a)
        };
        let mut checked = 0;
        for (a, b) in img.data.iter().zip(&out.data) {
            let [_, aa, ab] = oklab(*a);
            if libm::sqrtf(aa * aa + ab * ab) > 0.03 && a != b {
                let d = (hue(*a) - hue(*b)).abs();
                let d = d.min(2.0 * core::f32::consts::PI - d);
                assert!(d < 0.03, "{a:?} → {b:?}");
                checked += 1;
            }
        }
        assert!(checked > 100);
        // The top is darker than the bottom.
        assert!(oklab(out.data[40 + 20])[0] < oklab(img.data[40 + 20])[0]);
    }
}
