//! White Cleaner · `white_cleaner` (BUILD_PLAN §6.63, guide p.328).
//!
//! Tile-safe, no statistics: `w = smooth(tth, 1, L)·(1 − smooth(0.02 + 0.1·tr, 0.06 + 0.2·tr, C))`;
//! Oklab `a·(1 − ts·w)`, `b·(1 − ts·w)`. Clear colours are untouched.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::white_cleaner::Params;
use crate::space::{fit, from_oklab, map_image, oklab, ImageE};
use crate::stats::Stats;
use azo_core::math::smooth;

pub const INFO: FilterInfo = FilterInfo {
    id: "white_cleaner",
    name: "White Cleaner",
    name_key: "filter.white_cleaner",
    page: 328,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Strong", "Bright Only"],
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
            threshold: 80.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (ts, tth, tr) = (p.strength / 100.0, p.threshold / 100.0, p.reach / 100.0);
    if ts == 0.0 {
        return img.clone();
    }
    map_image(img, |px| {
        let [l, a, b] = oklab(px);
        let c = libm::sqrtf(a * a + b * b);
        let w = smooth(tth, 1.0, l) * (1.0 - smooth(0.02 + 0.1 * tr, 0.06 + 0.2 * tr, c));
        if w == 0.0 {
            return px;
        }
        let k = 1.0 - ts * w;
        fit(from_oklab([l, a * k, b * k]))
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

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::WhiteCleaner(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::WhiteCleaner);
    }

    #[test]
    fn cleans_tinted_whites_only() {
        let p = FilterKind::WhiteCleaner.look(1).unwrap();
        let white = flat(2, 2, [0.97, 0.95, 0.9]);
        let red = flat(2, 2, [0.9, 0.2, 0.2]);
        let c = |q: [f32; 3]| {
            let [_, a, b] = oklab(q);
            libm::sqrtf(a * a + b * b)
        };
        assert!(c(run(&p, &white).data[0]) < 0.5 * c(white.data[0]));
        assert_eq!(run(&p, &red), red);
    }
}
