//! Night Look · `night` (BUILD_PLAN §6.43, guide p.315).
//!
//! `q = lerp(p, blur(p, 1.5 %·tb), tb)` in linear light (less detail); contrast (shared curve); brightness;
//! `sat(q, 0.5)`; tint `softlight(q, hue_rgb(hue, 0.6))` by `tcs` (Neutral = no tint).

use super::{blur_rgb, brighten, contrast_l, on_l, FilterCtx};
use crate::blend::soft_light3;
use crate::registry::FilterInfo;
use crate::settings::night::{NightColor, Params};
use crate::space::{enc3, fit, hue_rgb, lin3, map_image, sat, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "night",
    name: "Night Look",
    name_key: "filter.night",
    page: 315,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    // Blue first: it is the default colour, and look 01 is what a new filter gets.
    looks: &["Blue", "Neutral", "Green", "Violet", "Amber"],
};

pub const BLUR_PCT: f32 = 1.5;

pub fn look(n: usize) -> Option<Params> {
    let c = [
        NightColor::Blue,
        NightColor::Neutral,
        NightColor::Green,
        NightColor::Violet,
        NightColor::Amber,
    ];
    Some(Params {
        color: *c.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tb = p.blur / 100.0;
    let mut q = if tb > 0.0 {
        let lin = to_linear(img);
        let b = blur_rgb(&lin, BLUR_PCT * tb, ctx.radii);
        let mut o = img.clone();
        for (i, px) in o.data.iter_mut().enumerate() {
            let (a, bb) = (lin3(*px), b.data[i]);
            *px = fit(enc3([0, 1, 2].map(|k| lerp(a[k], bb[k], tb))));
        }
        o
    } else {
        img.clone()
    };
    if p.contrast != 0.0 {
        q = on_l(&q, |l| contrast_l(l, p.contrast));
    }
    q = brighten(q, p.brightness);
    let tint = p.color.hue().map(|h| hue_rgb(h, 0.6));
    let tcs = p.color_strength / 100.0;
    map_image(&q, |px| {
        let s = sat(px, 0.5);
        match tint {
            Some(c) if tcs > 0.0 => {
                let t = soft_light3(s, c);
                fit([0, 1, 2].map(|k| lerp(s[k], t[k], tcs)))
            }
            _ => fit(s),
        }
    })
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    2.0 * BLUR_PCT * p.blur / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::FilterKind;
    use crate::space::oklab;

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Night);
    }

    #[test]
    fn darker_and_bluer() {
        let img = photo(60, 40);
        let out = run(&FilterKind::Night.look(0).unwrap(), &img);
        let ml = |im: &ImageE| im.data.iter().map(|q| oklab(*q)[0]).sum::<f32>();
        assert!(ml(&out) < ml(&img));
        assert!(mean(&out, 2) > mean(&out, 0));
    }
}
