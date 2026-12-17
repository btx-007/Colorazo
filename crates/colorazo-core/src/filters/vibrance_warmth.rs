//! Vibrance & Warmth · `vibrance_warmth` (BUILD_PLAN §6.5, guide p.276).
//!
//! `sat(p, 1 + ts)`; vibrance (the shared [`vibrance`]: most on low saturations, less on skin); `warm(tw)`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::vibrance_warmth::Params;
use crate::space::{fit, map_image, sat, vibrance, warm, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "vibrance_warmth",
    name: "Vibrance & Warmth",
    name_key: "filter.vibrance_warmth",
    page: 276,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Default", "Cool Vivid", "Warm Gentle"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            vibrance: 40.0,
            warmth: -20.0,
            ..d
        },
        2 => Params {
            vibrance: 15.0,
            warmth: 35.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (ts, tv, tw) = (p.saturation / 100.0, p.vibrance / 100.0, p.warmth / 100.0);
    if ts == 0.0 && tv == 0.0 && tw == 0.0 {
        return img.clone();
    }
    map_image(img, |px| {
        let q = fit(sat(px, 1.0 + ts));
        let q = fit(vibrance(q, tv));
        warm(q, tw)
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
    use crate::space::hsv;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            vibrance: 0.0,
            warmth: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::VibranceWarmth(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::VibranceWarmth);
    }

    #[test]
    fn vibrance_lifts_dull_colours_more() {
        let dull = flat(2, 2, [0.5, 0.45, 0.4]);
        let vivid = flat(2, 2, [0.8, 0.3, 0.1]);
        let p = FilterParams::VibranceWarmth(Params {
            vibrance: 60.0,
            warmth: 0.0,
            ..Params::default()
        });
        let gain = |im: &ImageE| hsv(run(&p, im).data[0]).1 / hsv(im.data[0]).1;
        assert!(gain(&dull) > gain(&vivid));
    }
}
