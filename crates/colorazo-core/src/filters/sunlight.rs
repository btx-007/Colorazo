//! Sunlight · `sunlight` (BUILD_PLAN §6.57, guide p.323).
//!
//! `warm(p, 0.6·tt·(0.4 + 0.6·wH))`; `L' = L + tl·(0.2·wM + 0.15·wH)`; contrast; saturation; brightness.

use super::{brighten, contrast_l, on_l, saturate, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::sunlight::Params;
use crate::space::{map_image, oklab, w_h, w_m, warm, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "sunlight",
    name: "Sunlight",
    name_key: "filter.sunlight",
    page: 323,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Sunny", "Golden Hour", "Bright Day"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            temperature: 80.0,
            ..d
        },
        2 => Params {
            light_strength: 70.0,
            temperature: 40.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tt, tl) = (p.temperature / 100.0, p.light_strength / 100.0);
    let mut cur = if tt == 0.0 {
        img.clone()
    } else {
        map_image(img, |px| {
            let l = oklab(px)[0];
            warm(px, 0.6 * tt * (0.4 + 0.6 * w_h(l)))
        })
    };
    if tl != 0.0 || p.contrast != 0.0 {
        cur = on_l(&cur, |l| {
            if tl != 0.0 {
                for v in &mut l.data {
                    *v = (*v + tl * (0.2 * w_m(*v) + 0.15 * w_h(*v))).clamp(0.0, 1.0);
                }
            }
            contrast_l(l, p.contrast);
        });
    }
    brighten(saturate(cur, p.saturation), p.brightness)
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
            light_strength: 0.0,
            temperature: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            brightness: 0.0,
        };
        assert_eq!(run(&FilterParams::Sunlight(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Sunlight);
    }

    #[test]
    fn brighter_and_warmer() {
        let img = photo(40, 30);
        let out = run(&FilterKind::Sunlight.look(0).unwrap(), &img);
        let ml = |im: &ImageE| im.data.iter().map(|q| oklab(*q)[0]).sum::<f32>();
        assert!(ml(&out) > ml(&img));
        assert!(mean(&out, 0) - mean(&out, 2) > mean(&img, 0) - mean(&img, 2));
    }
}
