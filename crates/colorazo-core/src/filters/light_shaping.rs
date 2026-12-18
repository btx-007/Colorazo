//! Light Shaping · `light_shaping` (filter 65; not in the reference guide). Broad areas lighter than their
//! wide surroundings get brighter, darker ones darker, as soft pools of light and shade (like many
//! feathered radial filters); texture inside them keeps its contrast. The maths is the shared
//! `azo_core::filters::light_shaping` (also in Silverazo), run on Oklab `L` with hue and chroma kept
//! ([`on_l`]).

use super::{on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::light_shaping::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::filters::light_shaping;
use azo_core::Field;

pub const INFO: FilterInfo = FilterInfo {
    id: "light_shaping",
    name: "Light Shaping",
    name_key: "filter.light_shaping",
    page: 0,
    blend_allowed: true,
    // Blurs of up to 9 × the area size: too wide for PhotoCraft's tiles.
    plugin_safe: false,
    needs_stats: false,
    looks: &[
        "Standard",
        "Gentle",
        "Strong",
        "Light Only",
        "Shadows Only",
        "Wide Areas",
        "Small Areas",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    let (brighten, darken, size) = match n {
        0 => (60.0, 60.0, 5.0),
        1 => (35.0, 35.0, 5.0),
        2 => (90.0, 90.0, 5.0),
        3 => (70.0, 0.0, 5.0),
        4 => (0.0, 70.0, 5.0),
        5 => (60.0, 60.0, 10.0),
        6 => (60.0, 60.0, 2.5),
        _ => return None,
    };
    Some(Params {
        brighten,
        darken,
        size,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let brighten = Field::constant(p.brighten / 100.0);
    let darken = Field::constant(p.darken / 100.0);
    if light_shaping::is_identity(&brighten, &darken) {
        return img.clone();
    }
    on_l(img, |l| {
        let sigma = ctx.radii.px(p.size, l);
        light_shaping::apply(l, &p.values(), &brighten, &darken, sigma);
    })
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.brighten > 0.0 || p.darken > 0.0 {
        light_shaping::reach_pct(p.size)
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
            brighten: 0.0,
            darken: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::LightShaping(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::LightShaping);
    }

    #[test]
    fn changes_a_photo() {
        let img = photo(80, 60);
        let out = run(&FilterKind::LightShaping.look(2).unwrap(), &img);
        assert_ne!(out, img);
    }
}
