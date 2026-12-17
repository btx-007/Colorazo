//! Color Overlay · `color_overlay` (BUILD_PLAN §6.9, guide p.286).
//!
//! `q = sat(p, 1 + to)`; `c = setL(hue_rgb(h, tcs), L(q))`; `out = lerp(q, c, tst)`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::color_overlay::Params;
use crate::space::{fit, hue_rgb, map_image, oklab, sat, set_l, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "color_overlay",
    name: "Color Overlay",
    name_key: "filter.color_overlay",
    page: 286,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Amber", "Steel Blue", "Rose", "Olive", "Faded"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params { hue: 210.0, ..d },
        2 => Params {
            hue: 340.0,
            strength: 30.0,
            ..d
        },
        3 => Params { hue: 70.0, ..d },
        4 => Params {
            strength: 25.0,
            original_saturation: -40.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (to, tst) = (p.original_saturation / 100.0, p.strength / 100.0);
    if to == 0.0 && tst == 0.0 {
        return img.clone();
    }
    let colour = hue_rgb(p.hue, p.color_saturation / 100.0);
    map_image(img, |px| {
        let q = fit(sat(px, 1.0 + to));
        if tst == 0.0 {
            return q;
        }
        let c = fit(set_l(colour, oklab(q)[0]));
        fit([0, 1, 2].map(|k| lerp(q[k], c[k], tst)))
    })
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
        assert_eq!(run(&FilterParams::ColorOverlay(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::ColorOverlay);
    }

    #[test]
    fn full_strength_keeps_lightness() {
        let img = photo(30, 20);
        let p = FilterParams::ColorOverlay(Params {
            strength: 100.0,
            ..Params::default()
        });
        let out = run(&p, &img);
        let ml =
            |im: &ImageE| im.data.iter().map(|q| oklab(*q)[0]).sum::<f32>() / im.data.len() as f32;
        assert!((ml(&out) - ml(&img)).abs() < 0.02);
    }
}
