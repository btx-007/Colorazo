//! Autumn Warmth · `autumn` (BUILD_PLAN §6.38, guide p.311).
//!
//! `w = F(p)·ts` (foliage mask); the HSV hue moves to the target (Gold 60°, Amber 40°, Red 20°) by
//! `min(1, w)·Δh`; then `sat(1 + 0.3w + tsat·w)`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::autumn::{Method, Params};
use crate::space::{fit, foliage, hsv, hue_diff, map_image, sat, with_hsv_hue, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "autumn",
    name: "Autumn Warmth",
    name_key: "filter.autumn",
    page: 311,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Gold", "Amber", "Red"],
};

pub fn look(n: usize) -> Option<Params> {
    let m = [Method::Gold, Method::Amber, Method::Red];
    Some(Params {
        method: *m.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (ts, tsat) = (p.strength / 100.0, p.saturation / 100.0);
    if ts == 0.0 {
        return img.clone();
    }
    let target = p.method.target_hue();
    map_image(img, |px| {
        let w = foliage(px) * ts;
        if w == 0.0 {
            return px;
        }
        let h = hsv(px).0;
        let q = with_hsv_hue(px, h + w.min(1.0) * hue_diff(target, h));
        fit(sat(q, 1.0 + 0.3 * w + tsat * w))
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
        assert_eq!(run(&FilterParams::Autumn(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Autumn);
    }

    #[test]
    fn leaves_turn_warmer() {
        let green = flat(2, 2, [0.3, 0.55, 0.2]);
        let p = FilterKind::Autumn.look(2).unwrap();
        assert!(hsv(run(&p, &green).data[0]).0 < hsv(green.data[0]).0);
    }
}
