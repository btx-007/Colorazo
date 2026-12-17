//! Duotone · `duotone` (BUILD_PLAN §6.18, guide p.291).
//!
//! `g = Y(p)` after contrast; `c = hue_rgb(h, tcs)`; `d = overlay(g, c)`; glow
//! `d = lerp(d, screen(d, blurE(d, 2 %)), 0.5·tb)`; `out = lerp(d, setL(p, L(d)), to)` (the original colour
//! comes back at the duotone's lightness).

use super::{blur_rgb, contrast_l, FilterCtx};
use crate::blend::{overlay, screen};
use crate::registry::FilterInfo;
use crate::settings::duotone::Params;
use crate::space::{fit, hue_rgb, luma, oklab, set_l, ImageE};
use crate::stats::Stats;
use azo_core::image::GrayF32;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "duotone",
    name: "Duotone",
    name_key: "filter.duotone",
    page: 291,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Warm Duotone", "Blue", "Soft Rose", "Green Print"],
};

/// Glow blur σ, % of the short side.
pub const GLOW_SIGMA_PCT: f32 = 2.0;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params { hue: 215.0, ..d },
        2 => Params {
            hue: 345.0,
            blur: 60.0,
            ..d
        },
        3 => Params {
            hue: 100.0,
            original_color: 0.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let mut g = GrayF32 {
        w: img.w,
        h: img.h,
        data: img.data.iter().map(|q| luma(*q).clamp(0.0, 1.0)).collect(),
    };
    contrast_l(&mut g, p.contrast);
    let c = hue_rgb(p.hue, p.color_saturation / 100.0);
    let mut d = img.clone();
    for (px, v) in d.data.iter_mut().zip(&g.data) {
        *px = [0, 1, 2].map(|k| overlay(*v, c[k]));
    }
    let tb = p.blur / 100.0;
    if tb > 0.0 {
        let b = blur_rgb(&d, GLOW_SIGMA_PCT, ctx.radii);
        for (px, q) in d.data.iter_mut().zip(&b.data) {
            *px = [0, 1, 2].map(|k| lerp(px[k], screen(px[k], q[k]), 0.5 * tb));
        }
    }
    let to = p.original_color / 100.0;
    for (px, orig) in d.data.iter_mut().zip(&img.data) {
        let q = if to > 0.0 {
            let back = fit(set_l(*orig, oklab(*px)[0]));
            [0, 1, 2].map(|k| lerp(px[k], back[k], to))
        } else {
            *px
        };
        *px = fit(q);
    }
    d
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.blur > 0.0 {
        2.0 * GLOW_SIGMA_PCT
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Duotone);
    }

    #[test]
    fn without_original_colour_only_the_luma_matters() {
        // Two colours of the same luma give the same duotone.
        let a = [0.6, 0.4, 0.3];
        let y = luma(a);
        let b = [y, y, y];
        let p = FilterParams::Duotone(Params {
            original_color: 0.0,
            blur: 0.0,
            ..Params::default()
        });
        let qa = run(&p, &flat(2, 2, a)).data[0];
        let qb = run(&p, &flat(2, 2, b)).data[0];
        assert!(max_diff(&flat(1, 1, qa), &flat(1, 1, qb)) < 1e-5);
        // And it is tinted (warm hue 35°).
        assert!(qa[0] > qa[2]);
    }
}
