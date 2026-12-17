//! Fog · `fog` (BUILD_PLAN §6.26, guide p.296). Built in phase 3 because Graduated Fog uses it.
//!
//! In linear light: `B = blurLin(p, (0.5 + 4·tb) %)`; fog colour `f = lin(lerp(grey(fb), hue_rgb(h, 0.5), tt))`;
//! `out = lerp(p, lerp(B, f, 0.4), tf)`.

use super::{blur_rgb, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::fog::Params;
use crate::space::{enc3, fit, hue_rgb, lin3, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "fog",
    name: "Fog",
    name_key: "filter.fog",
    page: 296,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Morning Fog", "Dense", "Blue Mist"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            fog: 70.0,
            blur: 70.0,
            ..d
        },
        2 => Params {
            fog_tint: 20.0,
            fog_hue: 210.0,
            ..d
        },
        _ => return None,
    })
}

/// Blur σ for blur slider `tb` (0..1), % of the short side.
pub fn blur_pct(tb: f32) -> f32 {
    0.5 + 4.0 * tb
}

/// The fully fogged image (`tf` = 1) as encoded values, for Fog and Graduated Fog.
pub fn fogged(img: &ImageE, p: &Params, ctx: &FilterCtx) -> ImageE {
    let lin = to_linear(img);
    let b = blur_rgb(&lin, blur_pct(p.blur / 100.0), ctx.radii);
    let fb = p.fog_brightness / 100.0;
    let tint = hue_rgb(p.fog_hue, 0.5);
    let f = lin3([0, 1, 2].map(|k| lerp(fb, tint[k], p.fog_tint / 100.0)));
    let mut out = b;
    for px in &mut out.data {
        *px = enc3([0, 1, 2].map(|k| lerp(px[k], f[k], 0.4)));
    }
    out
}

/// `lerp(p, fog, t)` in linear light, `t` per pixel.
pub fn mix_fog(img: &ImageE, fog: &ImageE, t: impl Fn(usize) -> f32 + Sync + Send) -> ImageE {
    let mut out = img.clone();
    crate::space::map_indexed(&mut out, |i, px| {
        let w = t(i);
        if w == 0.0 {
            return px;
        }
        let (a, b) = (lin3(px), lin3(fog.data[i]));
        fit(enc3([0, 1, 2].map(|k| lerp(a[k], b[k], w))))
    });
    out
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tf = p.fog / 100.0;
    if tf == 0.0 {
        return img.clone();
    }
    let fog = fogged(img, p, ctx);
    mix_fog(img, &fog, |_| tf)
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.fog > 0.0 {
        2.0 * blur_pct(p.blur / 100.0)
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
            fog: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Fog(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Fog);
    }

    #[test]
    fn fog_lifts_darks_and_lowers_contrast() {
        let img = photo(60, 40);
        let out = run(&FilterKind::Fog.look(1).unwrap(), &img);
        let range = |im: &ImageE| {
            let v: alloc::vec::Vec<f32> = im.data.iter().map(|q| q[1]).collect();
            v.iter().cloned().fold(0.0, f32::max) - v.iter().cloned().fold(1.0, f32::min)
        };
        assert!(range(&out) < range(&img));
        assert!(mean(&out, 1) > mean(&img, 1));
    }
}
