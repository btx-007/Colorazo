//! Two-Color Filter · `bicolor` (BUILD_PLAN §6.2, guide p.275).
//!
//! `m = G(shift, rotation, blend)`; `c = lerp(hue_rgb(h_low, s), hue_rgb(h_up, s), m)`; `out = softlight(p, c)`.
//! Shared with Two-Color Custom ([`two_colors`]).

use super::FilterCtx;
use crate::blend::soft_light3;
use crate::filters::shapes::Gradient;
use crate::registry::FilterInfo;
use crate::settings::bicolor::{Params, Set, VARIATION_SATURATION};
use crate::space::{fit, hue_rgb, map_indexed, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "bicolor",
    name: "Two-Color Filter",
    name_key: "filter.bicolor",
    page: 275,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Cool/Warm",
        "Moss",
        "Violet/Rose",
        "Teal/Magenta",
        "Sky/Sand",
        "Green/Brown",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    Some(Params {
        set: *Set::ALL.get(n)?,
        variation: 2,
        ..Params::default()
    })
}

/// Soft light with a colour that goes from `lower` (bottom) to `upper` (top) along the gradient `g`.
pub fn two_colors(img: &ImageE, g: &Gradient, upper: [f32; 3], lower: [f32; 3]) -> ImageE {
    let w = img.w as usize;
    let mut out = img.clone();
    map_indexed(&mut out, |i, p| {
        let m = g.at(i % w, i / w);
        let c = [0, 1, 2].map(|k| lerp(lower[k], upper[k], m));
        fit(soft_light3(p, c))
    });
    out
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (hu, hl) = p.set.hues();
    let s = VARIATION_SATURATION[(p.variation.clamp(1, 4) - 1) as usize];
    let g = p.gradient.gradient(&ctx.canvas);
    two_colors(img, &g, hue_rgb(hu, s), hue_rgb(hl, s))
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(_p: &Params) -> f32 {
    0.0
}

#[cfg(test)]
mod tests {
    use crate::filters::testing::*;
    use crate::registry::FilterKind;

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Bicolor);
    }

    #[test]
    fn cool_top_and_warm_bottom() {
        let img = flat(20, 40, [0.5, 0.5, 0.5]);
        let out = run(&FilterKind::Bicolor.look(0).unwrap(), &img);
        let top = out.data[2 * 20 + 10];
        let bottom = out.data[37 * 20 + 10];
        assert!(top[2] > top[0], "top {top:?}");
        assert!(bottom[0] > bottom[2], "bottom {bottom:?}");
    }
}
