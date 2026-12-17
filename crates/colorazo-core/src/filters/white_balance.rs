//! White Balance · `white_balance` (BUILD_PLAN §6.62, guide p.327).
//!
//! With a picked colour `c` (linear RGB): gains `Y(c)/c` per channel turn `c` neutral; each pixel's linear
//! luminance is kept. Then `warm(temperature)`. Picking a neutral area changes nothing; a coloured area
//! introduces the opposite cast.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::white_balance::Params;
use crate::space::{gain_keep_luminance, luma, map_image, warm, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "white_balance",
    name: "White Balance",
    name_key: "filter.white_balance",
    page: 327,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Neutral"],
};

/// Limits of the per-channel gain.
pub const GAIN_LIMITS: (f32, f32) = (0.25, 4.0);

pub fn look(n: usize) -> Option<Params> {
    (n == 0).then(Params::default)
}

/// Per-channel gains that make `c` neutral.
pub fn gains(c: [f32; 3]) -> [f32; 3] {
    let y = luma(c);
    c.map(|v| (y / v.max(1e-4)).clamp(GAIN_LIMITS.0, GAIN_LIMITS.1))
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let g = p.picked.map(gains).filter(|g| *g != [1.0; 3]);
    if g.is_none() && p.temperature == 0.0 {
        return img.clone();
    }
    let tt = p.temperature / 100.0;
    map_image(img, |px| {
        let q = match g {
            Some(g) => gain_keep_luminance(px, g),
            None => px,
        };
        warm(q, tt)
    })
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
    use crate::space::{enc3, lin3};

    #[test]
    fn neutral_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterKind::WhiteBalance.look(0).unwrap(), &img), img);
        // Picking a grey changes nothing.
        let p = Params {
            picked: Some([0.3; 3]),
            ..Params::default()
        };
        assert!(max_diff(&run(&FilterParams::WhiteBalance(p), &img), &img) < 1e-6);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::WhiteBalance);
    }

    /// BUILD_PLAN §12 phase 3: a picked grey patch becomes neutral, |a|, |b| < 0.005 in Oklab.
    #[test]
    fn picked_grey_patch_is_neutral_in_oklab() {
        for cast in [[0.5, 0.4, 0.25], [0.2, 0.25, 0.35], [0.7, 0.75, 0.6]] {
            let img = flat(4, 4, enc3(cast));
            let p = Params {
                picked: Some(cast),
                ..Params::default()
            };
            let [_, a, b] = crate::space::oklab(run(&FilterParams::WhiteBalance(p), &img).data[0]);
            assert!(a.abs() < 0.005 && b.abs() < 0.005, "{cast:?}: {a} {b}");
        }
    }

    #[test]
    fn picked_colour_becomes_neutral() {
        let cast = [0.5, 0.4, 0.25];
        let img = flat(4, 4, enc3(cast));
        let p = Params {
            picked: Some(cast),
            ..Params::default()
        };
        let out = lin3(run(&FilterParams::WhiteBalance(p), &img).data[0]);
        assert!(
            (out[0] - out[1]).abs() < 2e-3 && (out[1] - out[2]).abs() < 2e-3,
            "{out:?}"
        );
    }
}
