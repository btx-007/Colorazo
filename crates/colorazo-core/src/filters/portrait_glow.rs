//! Portrait Glow · `portrait_glow` (BUILD_PLAN §6.28, guide p.297).
//!
//! In linear light: `B = blur(p, (0.5 + 2.5·ts) %)`; `g = screen(p, B)`; `out = lerp(p, softlight(g, B), tg)`;
//! then `warm(tw)` and saturation.

use super::{blur_rgb, saturate, FilterCtx};
use crate::blend::{screen, soft_light};
use crate::registry::FilterInfo;
use crate::settings::portrait_glow::Params;
use crate::space::{enc3, fit, lin3, map_image, to_linear, warm, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "portrait_glow",
    name: "Portrait Glow",
    name_key: "filter.portrait_glow",
    page: 297,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Soft Glow", "Warm Glow", "Dreamy"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            glow_warmth: 40.0,
            ..d
        },
        2 => Params {
            glow: 75.0,
            softness: 70.0,
            saturation: -20.0,
            ..d
        },
        _ => return None,
    })
}

pub fn sigma_pct(p: &Params) -> f32 {
    0.5 + 2.5 * p.softness / 100.0
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tg = p.glow / 100.0;
    let mut cur = if tg == 0.0 {
        img.clone()
    } else {
        let lin = to_linear(img);
        let b = blur_rgb(&lin, sigma_pct(p), ctx.radii);
        let mut out = img.clone();
        for (i, px) in out.data.iter_mut().enumerate() {
            let (a, bb) = (lin3(*px), b.data[i]);
            *px = fit(enc3([0, 1, 2].map(|k| {
                let g = screen(a[k], bb[k]);
                lerp(a[k], soft_light(g, bb[k]), tg)
            })));
        }
        out
    };
    if p.glow_warmth != 0.0 {
        let tw = p.glow_warmth / 100.0;
        cur = map_image(&cur, |px| warm(px, tw));
    }
    saturate(cur, p.saturation)
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.glow > 0.0 {
        2.0 * sigma_pct(p)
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
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            glow: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::PortraitGlow(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::PortraitGlow);
    }

    #[test]
    fn glow_changes_the_image() {
        let img = photo(60, 40);
        let out = run(&FilterKind::PortraitGlow.look(0).unwrap(), &img);
        assert!(max_diff(&out, &img) > 0.01);
    }
}
