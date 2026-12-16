//! Haze Removal · `haze` (BUILD_PLAN §6.7, guide pp. 277–278): the shared dark-channel haze removal of
//! `azo-core`, on linear RGB.
//!
//! The atmospheric light is measured once (on the proxy, [`measure`]) and reused by the full-resolution
//! render and every tile, as in Silverazo. Without a measurement (the plug-in) the filter measures it on
//! the image it gets.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::haze::Params;
use crate::space::{fit, map_image, to_encoded, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::filters::haze;

pub const INFO: FilterInfo = FilterInfo {
    id: "haze",
    name: "Haze Removal",
    name_key: "filter.haze",
    page: 277,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Light", "Strong"],
};

pub fn look(n: usize) -> Option<Params> {
    let intensity = match n {
        0 => 70.0,
        1 => 35.0,
        2 => 95.0,
        _ => return None,
    };
    Some(Params { intensity })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, stats: Option<&Stats>) -> ImageE {
    if p.intensity <= 0.0 {
        return img.clone();
    }
    let light = stats.and_then(|s| s.get(0));
    let (clear, _) = haze::apply(
        &to_linear(img),
        p.intensity / 100.0,
        light,
        ctx.canvas_short(),
    );
    map_image(&to_encoded(&clear), fit)
}

/// The atmospheric light `A` of the filter's input.
pub fn measure(img: &ImageE, p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    (p.intensity > 0.0).then(|| Stats::one(haze::atmospheric_light(&to_linear(img))))
}

/// Min filter 0.7 % + guided filter 2 % (both sides) + 2σ of the 1 % contrast blur.
pub fn reach_pct(p: &Params) -> f32 {
    if p.intensity > 0.0 {
        0.7 + 4.0 + 2.0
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
        assert_eq!(run(&FilterParams::Haze(Params::default()), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Haze);
    }

    #[test]
    fn removes_a_veil() {
        // A pattern washed toward light grey: haze removal makes it darker and more contrasty.
        let mut img = photo(60, 40);
        for p in &mut img.data {
            *p = p.map(|v| 0.4 * v + 0.55);
        }
        let out = run(&FilterKind::Haze.look(0).unwrap(), &img);
        assert!(mean(&out, 3) < mean(&img, 3));
    }
}
