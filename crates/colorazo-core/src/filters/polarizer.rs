//! Polarizer · `polarizer` (BUILD_PLAN §6.49, guide p.318).
//!
//! Target hue `ht = 210 + (rotation − 90)·0.5`; sky mask `w = Wh(h; ht, 60°, 30°)` (times the colour weight, so
//! greys are not hit); Oklab `L' = L − 0.35·t·w·L`, chroma `C·(1 + 0.6·t·w)`; elsewhere the shared contrast curve
//! with `k = 0.2·t·(1 − w)`.

use super::{contrast_field, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::polarizer::Params;
use crate::space::{colour_weight, fit, from_oklab, hsv, hue_window, oklab, ImageE};
use crate::stats::Stats;
use alloc::vec::Vec;
use azo_core::image::GrayF32;

pub const INFO: FilterInfo = FilterInfo {
    id: "polarizer",
    name: "Polarizer",
    name_key: "filter.polarizer",
    page: 318,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Strong", "Light"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            strength: 80.0,
            ..d
        },
        2 => Params {
            strength: 25.0,
            ..d
        },
        _ => return None,
    })
}

/// The sky weight of a pixel for target hue `ht`.
#[inline]
pub fn sky(p: [f32; 3], ht: f32) -> f32 {
    let (h, s, _) = hsv(p);
    hue_window(h, ht, 60.0, 30.0) * colour_weight(s)
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let t = p.strength / 100.0;
    if t == 0.0 {
        return img.clone();
    }
    let ht = 210.0 + (p.rotation - 90.0) * 0.5;
    let w: Vec<f32> = img.data.iter().map(|q| sky(*q, ht)).collect();
    let mut lab: Vec<[f32; 3]> = img.data.iter().map(|q| oklab(*q)).collect();
    let mut l = GrayF32 {
        w: img.w,
        h: img.h,
        data: lab.iter().map(|v| v[0]).collect(),
    };
    contrast_field(
        &mut l,
        GrayF32 {
            w: img.w,
            h: img.h,
            data: w.iter().map(|wi| 0.2 * t * (1.0 - wi)).collect(),
        },
    );
    let mut out = img.clone();
    for (i, px) in out.data.iter_mut().enumerate() {
        let wi = w[i];
        let v = &mut lab[i];
        let changed = wi > 0.0 || l.data[i] != v[0];
        if !changed {
            continue;
        }
        v[0] = l.data[i] - 0.35 * t * wi * l.data[i];
        let k = 1.0 + 0.6 * t * wi;
        *px = fit(from_oklab([v[0], v[1] * k, v[2] * k]));
    }
    out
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
        assert_eq!(run(&FilterParams::Polarizer(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Polarizer);
    }

    #[test]
    fn darkens_and_deepens_the_sky() {
        let sky_img = flat(2, 2, [0.45, 0.65, 0.9]);
        let out = run(&FilterKind::Polarizer.look(1).unwrap(), &sky_img).data[0];
        let [l0, a0, b0] = oklab(sky_img.data[0]);
        let [l1, a1, b1] = oklab(out);
        assert!(l1 < l0);
        assert!(a1 * a1 + b1 * b1 > a0 * a0 + b0 * b0);
    }
}
