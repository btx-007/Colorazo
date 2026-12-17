//! Light Balance · `light_balance` (BUILD_PLAN §6.13, guide p.288).
//!
//! In linear light: gains cool `(0.82, 0.94, 1.22)` or warm `(1.20, 1.02, 0.78)`, `g = lerp(1, gains, t)`,
//! rescaled to keep the luminance; then brightness and contrast on L.

use super::{brighten, contrast_l, on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::light_balance::{Direction, Params};
use crate::space::{gain_keep_luminance, map_image, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "light_balance",
    name: "Light Balance",
    name_key: "filter.light_balance",
    page: 288,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Warm Up", "Cool Down", "Gentle Warm"],
};

pub const COOL_GAINS: [f32; 3] = [0.82, 0.94, 1.22];
pub const WARM_GAINS: [f32; 3] = [1.20, 1.02, 0.78];

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            direction: Direction::Cool,
            ..d
        },
        2 => Params {
            strength: 25.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let t = p.strength / 100.0;
    let mut cur = if t == 0.0 {
        img.clone()
    } else {
        let gains = match p.direction {
            Direction::Cool => COOL_GAINS,
            Direction::Warm => WARM_GAINS,
        };
        let g = gains.map(|v| lerp(1.0, v, t));
        map_image(img, |px| gain_keep_luminance(px, g))
    };
    if p.contrast != 0.0 {
        cur = on_l(&cur, |l| contrast_l(l, p.contrast));
    }
    brighten(cur, p.brightness)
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
        assert_eq!(run(&FilterParams::LightBalance(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::LightBalance);
    }

    #[test]
    fn warm_is_redder_and_cool_is_bluer() {
        let img = photo(40, 30);
        let warm = run(&FilterKind::LightBalance.look(0).unwrap(), &img);
        let cool = run(&FilterKind::LightBalance.look(1).unwrap(), &img);
        assert!(mean(&warm, 0) > mean(&img, 0) && mean(&warm, 2) < mean(&img, 2));
        assert!(mean(&cool, 2) > mean(&img, 2) && mean(&cool, 0) < mean(&img, 0));
    }
}
