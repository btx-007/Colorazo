//! Pastel · `pastel` (BUILD_PLAN §6.47, guide p.317).
//!
//! `q = lerp(p, screen(p, blur(p, 1 %)), 0.6·tso)` in linear light; `L' = L + 0.3·tb·(1 − L)`; contrast flattened
//! by 30 %; saturation; `out = lerp(p, q, tst)`.

use super::{blur_rgb, contrast_l, on_l, saturate, FilterCtx};
use crate::blend::screen;
use crate::registry::FilterInfo;
use crate::settings::pastel::Params;
use crate::space::{enc3, fit, lin3, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "pastel",
    name: "Pastel",
    name_key: "filter.pastel",
    page: 317,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Pastel", "Airy", "Soft Color"],
};

pub const SOFT_SIGMA_PCT: f32 = 1.0;
/// The contrast is flattened by this much, %.
pub const FLATTEN: f32 = -30.0;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            brightness: 50.0,
            saturation: -55.0,
            ..d
        },
        2 => Params {
            saturation: -20.0,
            softness: 60.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    if tst == 0.0 {
        return img.clone();
    }
    let tso = p.softness / 100.0;
    let mut q = if tso > 0.0 {
        let lin = to_linear(img);
        let b = blur_rgb(&lin, SOFT_SIGMA_PCT, ctx.radii);
        let mut o = img.clone();
        for (i, px) in o.data.iter_mut().enumerate() {
            let (a, bb) = (lin3(*px), b.data[i]);
            *px = fit(enc3(
                [0, 1, 2].map(|k| lerp(a[k], screen(a[k], bb[k]), 0.6 * tso)),
            ));
        }
        o
    } else {
        img.clone()
    };
    let tb = p.brightness / 100.0;
    q = on_l(&q, |l| {
        for v in &mut l.data {
            *v = (*v + 0.3 * tb * (1.0 - *v)).clamp(0.0, 1.0);
        }
        contrast_l(l, FLATTEN);
    });
    q = saturate(q, p.saturation);
    if tst < 1.0 {
        for (a, o) in q.data.iter_mut().zip(&img.data) {
            *a = fit([0, 1, 2].map(|k| lerp(o[k], a[k], tst)));
        }
    }
    q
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
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Pastel(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Pastel);
    }

    #[test]
    fn lighter_and_less_saturated() {
        let img = photo(60, 40);
        let out = run(&FilterKind::Pastel.look(1).unwrap(), &img);
        let s = |im: &ImageE| im.data.iter().map(|q| hsv(*q).1).sum::<f32>();
        assert!(mean(&out, 1) > mean(&img, 1));
        assert!(s(&out) < s(&img));
    }
}
