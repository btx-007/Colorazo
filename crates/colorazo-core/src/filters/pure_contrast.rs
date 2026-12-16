//! Pure Contrast · `pure_contrast` (BUILD_PLAN §6.12, guide p.288).
//!
//! The shared contrast curve (Standard) or local contrast with σ = 3 % (Dynamic), on Oklab L only, so
//! object colours (hue and chroma) do not change; then saturation and brightness.

use super::{brighten, contrast_l, on_l, saturate, structure_at, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::pure_contrast::{Method, Params};
use crate::space::ImageE;
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "pure_contrast",
    name: "Pure Contrast",
    name_key: "filter.pure_contrast",
    page: 288,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Normal", "Soft", "Strong", "Dynamic"],
};

/// Blur σ of the Dynamic method, % of the short side.
pub const DYNAMIC_SIGMA_PCT: f32 = 3.0;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            contrast: 15.0,
            ..d
        },
        2 => Params {
            contrast: 60.0,
            ..d
        },
        3 => Params {
            method: Method::Dynamic,
            contrast: 40.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let cur = if p.contrast == 0.0 {
        img.clone()
    } else {
        on_l(img, |l| match p.method {
            Method::Standard => contrast_l(l, p.contrast),
            Method::Dynamic => structure_at(l, p.contrast / 100.0, DYNAMIC_SIGMA_PCT, ctx.radii),
        })
    };
    brighten(saturate(cur, p.saturation), p.brightness)
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.method == Method::Dynamic && p.contrast != 0.0 {
        2.0 * DYNAMIC_SIGMA_PCT
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::oklab;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            contrast: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::PureContrast(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::PureContrast);
    }

    /// BUILD_PLAN §12 phase 2: hue and chroma unchanged (|Δ| < 1e-3) where no channel had to be fitted.
    #[test]
    fn hue_and_chroma_are_kept() {
        let mut img = photo(60, 40);
        for px in &mut img.data {
            *px = crate::space::sat(*px, 0.4);
        }
        for n in 0..INFO.looks.len() {
            let out = run(&FilterKind::PureContrast.look(n).unwrap(), &img);
            let mut checked = 0;
            for (a, b) in img.data.iter().zip(&out.data) {
                if b.iter().any(|v| *v <= 1e-4 || *v >= 1.0 - 1e-4) {
                    continue; // fitted into range
                }
                // Same a, b = same chroma and hue.
                let (la, lb) = (oklab(*a), oklab(*b));
                assert!(
                    (la[1] - lb[1]).abs() < 1e-3 && (la[2] - lb[2]).abs() < 1e-3,
                    "look {n}: {la:?} → {lb:?}"
                );
                checked += 1;
            }
            assert!(
                checked > img.data.len() / 2,
                "look {n}: only {checked} pixels checked"
            );
        }
    }

    #[test]
    fn more_contrast_spreads_tones() {
        let img = photo(40, 30);
        let spread = |im: &ImageE| {
            let m = mean(im, 3);
            im.data
                .iter()
                .map(|p| (crate::space::luma(*p) - m).abs())
                .sum::<f32>()
        };
        let out = run(&FilterKind::PureContrast.look(2).unwrap(), &img);
        assert!(spread(&out) > spread(&img));
    }
}
