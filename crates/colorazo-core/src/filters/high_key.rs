//! High Key · `high_key` (BUILD_PLAN §6.36, guide p.310).
//!
//! On Oklab L: `L1 = 1 − (1 − L)^(1 + 2·tb)` (toward white); the shared contrast curve; black protection
//! `L2 = lerp(L1, L, tp·(1 − smooth(0, 0.25, L)))`; then saturation.

use super::{contrast_l, on_l, saturate, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::high_key::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::math::{lerp, smooth};

pub const INFO: FilterInfo = FilterInfo {
    id: "high_key",
    name: "High Key",
    name_key: "filter.high_key",
    page: 310,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Bright", "Soft"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            brightness: 75.0,
            ..d
        },
        2 => Params {
            brightness: 40.0,
            contrast: -50.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tb, tp) = (p.brightness / 100.0, p.black_protection / 100.0);
    let cur = if tb == 0.0 && p.contrast == 0.0 {
        img.clone()
    } else {
        on_l(img, |l| {
            let orig = l.clone();
            let pw = crate::space::PowP::new(1.0 + 2.0 * tb);
            for v in &mut l.data {
                *v = 1.0 - pw.at(1.0 - *v);
            }
            contrast_l(l, p.contrast);
            for (v, o) in l.data.iter_mut().zip(&orig.data) {
                *v = lerp(*v, *o, tp * (1.0 - smooth(0.0, 0.25, *o)));
            }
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
    use crate::space::oklab;

    fn mean_l(im: &ImageE) -> f32 {
        im.data.iter().map(|p| oklab(*p)[0]).sum::<f32>() / im.data.len() as f32
    }

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            brightness: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::HighKey(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::HighKey);
    }

    /// BUILD_PLAN §12 phase 2: High Key raises the mean L.
    #[test]
    fn raises_mean_l() {
        let img = photo(60, 40);
        for n in 0..INFO.looks.len() {
            let out = run(&FilterKind::HighKey.look(n).unwrap(), &img);
            assert!(mean_l(&out) > mean_l(&img) + 0.02, "look {n}");
        }
    }
}
