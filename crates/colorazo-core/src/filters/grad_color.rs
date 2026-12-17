//! Graduated Color · `grad_color` (BUILD_PLAN §6.30, guide p.300).
//!
//! A glass filter (multiply): `c = hue_rgb(h, s)/max(channel)` (brightest channel = 1);
//! `out = lerp(p, p·c, ts·G)`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::grad_color::{GlassColor, Params};
use crate::space::{hue_rgb, map_indexed, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "grad_color",
    name: "Graduated Color",
    name_key: "filter.grad_color",
    page: 300,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Blue Sky", "Tobacco", "Orange", "Sunset", "Green", "Magenta", "Coral", "Gray",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    Some(Params {
        color: *GlassColor::ALL.get(n)?,
        ..Params::default()
    })
}

/// The glass colour of hue `h`, saturation `s`: brightest channel 1.
pub fn glass(h: f32, s: f32) -> [f32; 3] {
    let c = hue_rgb(h, s);
    let m = c[0].max(c[1]).max(c[2]).max(1e-6);
    c.map(|v| v / m)
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ts = p.strength / 100.0;
    let (h, s) = p.color.hue_sat();
    if ts == 0.0 || s == 0.0 {
        return img.clone();
    }
    let c = glass(h, s);
    let g = p.gradient.gradient(&ctx.canvas);
    let w = img.w as usize;
    let mut out = img.clone();
    map_indexed(&mut out, |i, px| {
        let t = ts * g.at(i % w, i / w);
        [0, 1, 2].map(|k| lerp(px[k], px[k] * c[k], t))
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
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::GradColor(p), &img), img);
        assert_eq!(run(&FilterKind::GradColor.look(7).unwrap(), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::GradColor);
    }

    #[test]
    fn blue_sky_tints_the_top() {
        let img = flat(20, 40, [0.7, 0.7, 0.7]);
        let out = run(&FilterKind::GradColor.look(0).unwrap(), &img);
        let top = out.data[20 + 5];
        assert!(top[2] > top[0]);
        assert_eq!(out.data[39 * 20 + 5], img.data[0]);
    }
}
