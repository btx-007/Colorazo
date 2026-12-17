//! Infrared · `infrared` (BUILD_PLAN §6.39, guide p.312).
//!
//! IR proxy `ir = 0.20r + 1.40g − 0.60b + 0.6·F(p)` (foliage bright, sky dark; tuned: F blurred 0.4 %, a soft
//! shoulder above 0.75 instead of the hard clamp), glow
//! `ir = lerp(ir, screen(ir, blur(ir, 1.5 %)), tg)`. B&W methods: grey `ir`; colour methods mix channels to false
//! colour: Classic `(ir, r, g)`, Red Foliage `(max(ir, r), 0.6g, 0.8b + 0.2ir)`, Gold `(ir, 0.85ir + 0.15g, b)`.
//! Then brightness and contrast on L; `out = lerp(p, result, tst)`.

use super::{brighten, contrast_l, on_l, FilterCtx};
use crate::blend::screen;
use crate::registry::FilterInfo;
use crate::settings::infrared::{Method, Params};
use crate::space::{fit, foliage, ImageE};
use crate::stats::Stats;
use azo_core::image::GrayF32;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "infrared",
    name: "Infrared",
    name_key: "filter.infrared",
    page: 312,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "B&W IR",
        "B&W IR Glow",
        "Color IR Classic",
        "Color IR Red Foliage",
        "Color IR Gold",
    ],
};

/// Glow blur σ, % of the short side.
pub const GLOW_SIGMA_PCT: f32 = 1.5;

pub fn look(n: usize) -> Option<Params> {
    let method = *Method::ALL.get(n)?;
    Some(Params {
        method,
        glow: if method == Method::BwIrGlow {
            40.0
        } else {
            0.0
        },
        ..Params::default()
    })
}

/// Blur σ of the foliage term, % of the short side (tuning: see docs/tuning.md).
pub const FOLIAGE_SIGMA_PCT: f32 = 0.4;
/// Above this the proxy rolls off softly toward 1 instead of being cut (tuning).
pub const SHOULDER: f32 = 0.75;

/// Soft roll-off of values above [`SHOULDER`] toward 1.
#[inline]
pub fn shoulder(x: f32) -> f32 {
    if x <= SHOULDER {
        x.max(0.0)
    } else {
        let r = 1.0 - SHOULDER;
        SHOULDER + r * (1.0 - libm::expf(-(x - SHOULDER) / r))
    }
}

/// The infrared proxy of an encoded pixel, with foliage weight `f` (0..1).
#[inline]
pub fn ir_of(p: [f32; 3], f: f32) -> f32 {
    shoulder(0.20 * p[0] + 1.40 * p[1] - 0.60 * p[2] + 0.6 * f)
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    if tst == 0.0 {
        return img.clone();
    }
    // The foliage mask is blurred a little so mottled leaves do not turn into patches.
    let f = GrayF32 {
        w: img.w,
        h: img.h,
        data: img.data.iter().map(|q| foliage(*q)).collect(),
    };
    let f = azo_core::blur::gaussian_blur(&f, ctx.radii.px(FOLIAGE_SIGMA_PCT, &f));
    let mut ir = GrayF32 {
        w: img.w,
        h: img.h,
        data: img
            .data
            .iter()
            .zip(&f.data)
            .map(|(q, fv)| ir_of(*q, *fv))
            .collect(),
    };
    let tg = p.glow / 100.0;
    if tg > 0.0 {
        let b = azo_core::blur::gaussian_blur(&ir, ctx.radii.px(GLOW_SIGMA_PCT, &ir));
        for (v, bv) in ir.data.iter_mut().zip(&b.data) {
            *v = lerp(*v, screen(*v, *bv), tg);
        }
    }
    let mut res = img.clone();
    for (px, &v) in res.data.iter_mut().zip(&ir.data) {
        let [r, g, b] = *px;
        *px = fit(match p.method {
            Method::BwIr | Method::BwIrGlow => [v; 3],
            Method::ColorIrClassic => [v, r, g],
            Method::ColorIrRedFoliage => [v.max(r), 0.6 * g, 0.8 * b + 0.2 * v],
            Method::ColorIrGold => [v, 0.85 * v + 0.15 * g, b],
        });
    }
    if p.contrast != 0.0 {
        res = on_l(&res, |l| contrast_l(l, p.contrast));
    }
    res = brighten(res, p.brightness);
    if tst < 1.0 {
        for (q, o) in res.data.iter_mut().zip(&img.data) {
            *q = fit([0, 1, 2].map(|k| lerp(o[k], q[k], tst)));
        }
    }
    res
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    let foliage = 2.0 * FOLIAGE_SIGMA_PCT;
    if p.glow > 0.0 {
        foliage + 2.0 * GLOW_SIGMA_PCT
    } else {
        foliage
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
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Infrared(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Infrared);
    }

    #[test]
    fn foliage_bright_and_sky_dark() {
        let p = FilterKind::Infrared.look(0).unwrap();
        let leaf = run(&p, &flat(2, 2, [0.3, 0.5, 0.2])).data[0];
        let sky = run(&p, &flat(2, 2, [0.4, 0.6, 0.9])).data[0];
        assert!(leaf[0] > 0.75 && sky[0] < 0.5 * leaf[0]);
        assert_eq!(leaf[0], leaf[2]);
    }
}
