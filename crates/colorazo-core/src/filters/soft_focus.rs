//! Soft Focus · `soft_focus` (BUILD_PLAN §6.6, guide p.277).
//!
//! In linear light, `σ = (0.3 + 2.7·td) %`. Blur: `B = blur(p, σ)`; Spread: `B = max(p, blur(p, σ))` (light
//! spreads, darks stay); Double: `B = 0.5·blur(p, σ) + 0.5·blur(p, 3σ)`. Brightness scales B by `2^(0.5·tb)`.
//! Per pixel `k = 0.6·tst·(1 + tsh·wS(L) + thl·wH(L)) / (1 + max(tsh, thl))`; `out = enc(lerp(lin p, B, k))`.

use super::{blur_rgb, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::soft_focus::{Method, Params};
use crate::space::{enc3, fit, lin3, oklab, to_linear, w_h, w_s, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "soft_focus",
    name: "Soft Focus",
    name_key: "filter.soft_focus",
    page: 277,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Classic", "Dreamy", "Subtle"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            method: Method::Spread,
            diffused_detail: 75.0,
            strength: 90.0,
            highlights: 30.0,
            ..d
        },
        2 => Params {
            diffused_detail: 35.0,
            strength: 45.0,
            ..d
        },
        _ => return None,
    })
}

/// Blur σ for the detail slider, % of the short side.
pub fn sigma_pct(p: &Params) -> f32 {
    0.3 + 2.7 * p.diffused_detail / 100.0
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    if tst == 0.0 {
        return img.clone();
    }
    let s = sigma_pct(p);
    let lin = to_linear(img);
    let mut b = blur_rgb(&lin, s, ctx.radii);
    match p.method {
        Method::Blur => {}
        Method::Spread => {
            for (q, o) in b.data.iter_mut().zip(&lin.data) {
                *q = [0, 1, 2].map(|k| q[k].max(o[k]));
            }
        }
        Method::Double => {
            let b3 = blur_rgb(&lin, 3.0 * s, ctx.radii);
            for (q, w) in b.data.iter_mut().zip(&b3.data) {
                *q = [0, 1, 2].map(|k| 0.5 * q[k] + 0.5 * w[k]);
            }
        }
    }
    let gain = libm::exp2f(0.5 * p.brightness / 100.0);
    let (tsh, thl) = (p.shadows / 100.0, p.highlights / 100.0);
    let norm = 1.0 + tsh.max(thl);
    let mut out = img.clone();
    for (i, px) in out.data.iter_mut().enumerate() {
        let l = oklab(*px)[0];
        let k = 0.6 * tst * (1.0 + tsh * w_s(l) + thl * w_h(l)) / norm;
        let (a, bb) = (lin3(*px), b.data[i]);
        *px = fit(enc3([0, 1, 2].map(|c| lerp(a[c], bb[c] * gain, k))));
    }
    out
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    let s = sigma_pct(p);
    match p.method {
        Method::Double => 6.0 * s,
        _ => 2.0 * s,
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
        assert_eq!(run(&FilterParams::SoftFocus(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::SoftFocus);
    }

    #[test]
    fn softens_detail() {
        let img = photo(60, 40);
        let out = run(&FilterKind::SoftFocus.look(0).unwrap(), &img);
        let tex = |im: &ImageE| {
            im.data
                .windows(2)
                .map(|w| (w[1][1] - w[0][1]).abs())
                .sum::<f32>()
        };
        assert!(tex(&out) < tex(&img));
    }
}
