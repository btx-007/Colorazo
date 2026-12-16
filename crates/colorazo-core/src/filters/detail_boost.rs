//! Detail Boost · `detail_boost` (BUILD_PLAN §6.17, guide p.290).
//!
//! On Oklab L: an edge-preserving base layer `guided_filter(L, r, 0.02)` (r = 1 / 3 / 6 % of the short side),
//! the base flattened and the detail amplified ([`super::detail`]); then contrast and saturation.

use super::{contrast_l, detail, on_l, saturate, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::detail_boost::{Params, Radius};
use crate::space::ImageE;
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "detail_boost",
    name: "Detail Boost",
    name_key: "filter.detail_boost",
    page: 290,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Normal", "Fine Detail", "Big Structures", "Extreme"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            radius: Radius::Small,
            detail: 60.0,
            ..d
        },
        2 => Params {
            radius: Radius::Large,
            detail: 50.0,
            ..d
        },
        3 => Params {
            detail: 85.0,
            saturation: -20.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let cur = if p.detail == 0.0 && p.contrast == 0.0 {
        img.clone()
    } else {
        on_l(img, |l| {
            detail(l, p.detail / 100.0, p.radius.percent(), ctx.radii);
            contrast_l(l, p.contrast);
        })
    };
    saturate(cur, p.saturation)
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

/// The guided filter averages twice over its radius.
pub fn reach_pct(p: &Params) -> f32 {
    if p.detail > 0.0 {
        2.0 * p.radius.percent()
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
            detail: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::DetailBoost(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::DetailBoost);
    }

    #[test]
    fn boosts_local_differences() {
        // Fine stripes on a gradient: their amplitude grows.
        let mut img = photo(80, 60);
        for (i, px) in img.data.iter_mut().enumerate() {
            let s = if (i % 80) % 4 < 2 { 0.03 } else { -0.03 };
            *px = px.map(|v| (v * 0.8 + 0.1 + s).clamp(0.0, 1.0));
        }
        let amp = |im: &ImageE| {
            let row = &im.data[30 * 80..31 * 80];
            row.windows(2)
                .map(|w| (crate::space::luma(w[0]) - crate::space::luma(w[1])).abs())
                .sum::<f32>()
        };
        let out = run(&FilterKind::DetailBoost.look(1).unwrap(), &img);
        assert!(amp(&out) > 1.3 * amp(&img), "{} {}", amp(&out), amp(&img));
    }
}
