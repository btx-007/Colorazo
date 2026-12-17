//! Muted Morning · `muted_morning` (BUILD_PLAN §6.44, guide p.315).
//!
//! `q = lerp(p, blur(p, 1 %), 0.5·ts)` (linear light); contrast; saturation; tint soft light with the colour at
//! 30 %; brightness; grain = the shared grain engine at `0.5·tg`.

use super::film_look::grain_layer;
use super::{add_grain, blur_rgb, brighten, contrast_l, on_l, saturate, FilterCtx};
use crate::blend::soft_light3;
use crate::registry::FilterInfo;
use crate::settings::muted_morning::{MorningColor, Params};
use crate::space::{enc3, fit, hue_rgb, lin3, map_image, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "muted_morning",
    name: "Muted Morning",
    name_key: "filter.muted_morning",
    page: 315,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Neutral", "Green", "Brown", "Violet"],
};

pub const SOFT_SIGMA_PCT: f32 = 1.0;
/// Strength of the colour tint.
pub const TINT: f32 = 0.3;

pub fn look(n: usize) -> Option<Params> {
    let c = [
        MorningColor::Neutral,
        MorningColor::Green,
        MorningColor::Brown,
        MorningColor::Violet,
    ];
    Some(Params {
        color: *c.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ts = p.softness / 100.0;
    let mut q = if ts > 0.0 {
        let lin = to_linear(img);
        let b = blur_rgb(&lin, SOFT_SIGMA_PCT, ctx.radii);
        let mut o = img.clone();
        for (i, px) in o.data.iter_mut().enumerate() {
            let (a, bb) = (lin3(*px), b.data[i]);
            *px = fit(enc3([0, 1, 2].map(|k| lerp(a[k], bb[k], 0.5 * ts))));
        }
        o
    } else {
        img.clone()
    };
    if p.contrast != 0.0 {
        q = on_l(&q, |l| contrast_l(l, p.contrast));
    }
    q = saturate(q, p.saturation);
    if let Some((h, s)) = p.color.tint() {
        let c = hue_rgb(h, s);
        q = map_image(&q, |px| {
            let t = soft_light3(px, c);
            fit([0, 1, 2].map(|k| lerp(px[k], t[k], TINT)))
        });
    }
    q = brighten(q, p.brightness);
    match grain_layer(0.5 * p.grain / 100.0, 1.0, ctx) {
        Some(layer) => add_grain(&q, &layer, 0.0, ctx),
        None => q,
    }
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.softness > 0.0 {
        2.0 * SOFT_SIGMA_PCT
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
            grain: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            softness: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::MutedMorning(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::MutedMorning);
    }

    #[test]
    fn muted() {
        let img = photo(60, 40);
        let out = run(&FilterKind::MutedMorning.look(0).unwrap(), &img);
        let s = |im: &ImageE| im.data.iter().map(|q| hsv(*q).1).sum::<f32>();
        assert!(s(&out) < s(&img));
    }
}
