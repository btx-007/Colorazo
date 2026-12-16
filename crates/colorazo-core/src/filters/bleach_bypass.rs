//! Bleach Bypass · `bleach_bypass` (BUILD_PLAN §6.4, guide p.276).
//!
//! `g = Y(p)`; `q = overlay(p, g)` per channel (luminance laid over the colour: the silver-retention look),
//! mixed `lerp(p, q, tg)`; `q = sat(q, 1 + ts)`; local contrast (structure on L, σ 1.5 %, amount `tl`);
//! brightness on L; then `warm(tw)` (look 04 Cool).

use super::{brighten, on_l, structure_at, FilterCtx};
use crate::blend::overlay;
use crate::registry::FilterInfo;
use crate::settings::bleach_bypass::Params;
use crate::space::{fit, luma, map_image, sat, warm, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "bleach_bypass",
    name: "Bleach Bypass",
    name_key: "filter.bleach_bypass",
    page: 276,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Classic", "Soft", "Hard", "Cool"],
};

/// Blur σ of the local contrast, % of the short side.
pub const LOCAL_SIGMA_PCT: f32 = 1.5;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            saturation: -25.0,
            global_contrast: 30.0,
            local_contrast: 20.0,
            ..d
        },
        2 => Params {
            saturation: -55.0,
            global_contrast: 80.0,
            local_contrast: 60.0,
            ..d
        },
        3 => Params { warmth: -30.0, ..d },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tg, ts) = (p.global_contrast / 100.0, p.saturation / 100.0);
    let mut cur = if tg == 0.0 && ts == 0.0 {
        img.clone()
    } else {
        map_image(img, |px| {
            let g = luma(px);
            let q = [0, 1, 2].map(|c| lerp(px[c], overlay(px[c], g), tg));
            fit(sat(q, 1.0 + ts))
        })
    };
    if p.local_contrast > 0.0 {
        cur = on_l(&cur, |l| {
            structure_at(l, p.local_contrast / 100.0, LOCAL_SIGMA_PCT, ctx.radii)
        });
    }
    cur = brighten(cur, p.brightness);
    if p.warmth != 0.0 {
        let tw = p.warmth / 100.0;
        cur = map_image(&cur, |px| warm(px, tw));
    }
    cur
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.local_contrast > 0.0 {
        2.0 * LOCAL_SIGMA_PCT
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::hsv;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            saturation: 0.0,
            global_contrast: 0.0,
            local_contrast: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::BleachBypass(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::BleachBypass);
    }

    #[test]
    fn desaturates_and_cool_is_bluer() {
        let img = photo(60, 40);
        let s = |im: &ImageE| im.data.iter().map(|p| hsv(*p).1).sum::<f32>();
        let classic = run(&FilterKind::BleachBypass.look(0).unwrap(), &img);
        assert!(s(&classic) < s(&img));
        let cool = run(&FilterKind::BleachBypass.look(3).unwrap(), &img);
        assert!(mean(&cool, 2) > mean(&classic, 2));
    }
}
