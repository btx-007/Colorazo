//! Graduated Custom · `grad_custom` (BUILD_PLAN §6.33, guide p.301): the glass filter of Graduated Color with
//! an upper colour weighted `G` and a lower colour weighted `1 − G`:
//! `out = p · lerp(1, c_u, tu·G) · lerp(1, c_l, tl·(1 − G))`; saturation of each colour = its strength.

use super::grad_color::glass;
use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::grad_custom::Params;
use crate::space::{map_indexed, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "grad_custom",
    name: "Graduated Custom",
    name_key: "filter.grad_custom",
    page: 301,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Blue Top", "Blue/Amber", "Purple Top"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            lower_strength: 30.0,
            ..d
        },
        2 => Params {
            upper_hue: 280.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tu, tl) = (p.upper_strength / 100.0, p.lower_strength / 100.0);
    if tu == 0.0 && tl == 0.0 {
        return img.clone();
    }
    // Full strength = the Graduated Color glass at saturation 0.8; strength scales both the colour and the mix.
    let cu = glass(p.upper_hue, 0.8 * tu);
    let cl = glass(p.lower_hue, 0.8 * tl);
    let g = p.gradient.gradient(&ctx.canvas);
    let w = img.w as usize;
    let mut out = img.clone();
    map_indexed(&mut out, |i, px| {
        let m = g.at(i % w, i / w);
        [0, 1, 2].map(|k| px[k] * lerp(1.0, cu[k], m) * lerp(1.0, cl[k], 1.0 - m))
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
            upper_strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::GradCustom(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::GradCustom);
    }

    #[test]
    fn blue_top_amber_bottom() {
        let img = flat(20, 40, [0.7, 0.7, 0.7]);
        let out = run(&FilterKind::GradCustom.look(1).unwrap(), &img);
        let (top, bottom) = (out.data[20 + 5], out.data[38 * 20 + 5]);
        assert!(top[2] > top[0] && bottom[0] > bottom[2]);
    }
}
