//! Solarization · `solarize` (BUILD_PLAN §6.56, guide p.322).
//!
//! Per channel (Color) or on the luma `Y` (B&W, grey result): values above the threshold are inverted,
//! `x' = x < th ? x : 1 − x`, with a 0.05-wide smooth transition; the result is stretched by
//! `1 / max(th, 1 − th)` so it reaches the full range; `out = lerp(p, x', strength)`; then saturation.

use super::{saturate, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::solarize::{Method, Params};
use crate::space::{fit, luma, map_image, ImageE};
use crate::stats::Stats;
use azo_core::math::{lerp, smooth};

pub const INFO: FilterInfo = FilterInfo {
    id: "solarize",
    name: "Solarization",
    name_key: "filter.solarize",
    page: 322,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Color", "B&W", "Low Threshold", "High Threshold"],
};

/// Width of the smooth transition around the threshold.
pub const TRANSITION: f32 = 0.05;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            method: Method::Bw,
            ..d
        },
        2 => Params {
            threshold: 30.0,
            ..d
        },
        3 => Params {
            threshold: 70.0,
            ..d
        },
        _ => return None,
    })
}

/// The solarisation curve for threshold `th` (0..1).
#[inline]
pub fn curve(x: f32, th: f32) -> f32 {
    let k = smooth(th - TRANSITION / 2.0, th + TRANSITION / 2.0, x);
    let folded = lerp(x, 1.0 - x, k);
    (folded / th.max(1.0 - th)).clamp(0.0, 1.0)
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ts = p.strength / 100.0;
    let cur = if ts == 0.0 {
        img.clone()
    } else {
        let th = p.threshold / 100.0;
        map_image(img, |px| {
            let q = match p.method {
                Method::Color => px.map(|x| curve(x, th)),
                Method::Bw => [curve(luma(px), th); 3],
            };
            fit([0, 1, 2].map(|c| lerp(px[c], q[c], ts)))
        })
    };
    saturate(cur, p.saturation)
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
    fn zero_strength_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Solarize(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Solarize);
    }

    #[test]
    fn curve_folds_at_the_threshold() {
        assert!((curve(0.2, 0.5) - 0.4).abs() < 1e-6);
        assert!((curve(0.9, 0.5) - 0.2).abs() < 1e-6);
        assert!(curve(1.0, 0.5) < 1e-6);
        // Continuous near the threshold.
        assert!((curve(0.49, 0.5) - curve(0.51, 0.5)).abs() < 0.1);
    }

    #[test]
    fn bw_is_grey() {
        let img = photo(30, 20);
        let p = Params {
            method: Method::Bw,
            strength: 100.0,
            ..Params::default()
        };
        let out = run(&FilterParams::Solarize(p), &img);
        assert!(out
            .data
            .iter()
            .all(|q| (q[0] - q[1]).abs() < 1e-6 && (q[1] - q[2]).abs() < 1e-6));
    }
}
