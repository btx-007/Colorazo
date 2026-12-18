//! Dodge & Burn · `dodge_burn` (filter 64; not in the reference guide). Small areas darker than their
//! surroundings get darker, brighter ones brighter. The maths is the shared
//! `azo_core::filters::dodge_burn` (also in Silverazo), run on Oklab `L` with hue and chroma kept
//! ([`on_l`]).

use super::{on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::dodge_burn::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::filters::dodge_burn;
use azo_core::Field;

pub const INFO: FilterInfo = FilterInfo {
    id: "dodge_burn",
    name: "Dodge & Burn",
    name_key: "filter.dodge_burn",
    page: 0,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Standard",
        "Subtle",
        "Strong",
        "Burn Only",
        "Dodge Only",
        "Fine Detail",
        "Large Areas",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    let (burn, dodge, size, threshold) = match n {
        0 => (50.0, 50.0, 1.0, 20.0),
        1 => (25.0, 25.0, 1.0, 25.0),
        2 => (85.0, 85.0, 1.0, 15.0),
        3 => (60.0, 0.0, 1.0, 20.0),
        4 => (0.0, 60.0, 1.0, 20.0),
        5 => (50.0, 50.0, 0.4, 15.0),
        6 => (50.0, 50.0, 3.0, 20.0),
        _ => return None,
    };
    Some(Params {
        burn,
        dodge,
        size,
        threshold,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let burn = Field::constant(p.burn / 100.0);
    let dodge = Field::constant(p.dodge / 100.0);
    if dodge_burn::is_identity(&burn, &dodge) {
        return img.clone();
    }
    on_l(img, |l| {
        let sigma = ctx.radii.px(p.size, l);
        dodge_burn::apply(l, &p.values(), &burn, &dodge, sigma);
    })
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

/// 2σ of the spot blur plus 2σ of the soft-edge blur (σ/4).
pub fn reach_pct(p: &Params) -> f32 {
    if p.burn > 0.0 || p.dodge > 0.0 {
        2.5 * p.size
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
            burn: 0.0,
            dodge: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::DodgeBurn(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::DodgeBurn);
    }

    #[test]
    fn spreads_tones_apart() {
        // Small dark and bright details get further from their surroundings: the spread of L grows.
        let img = photo(80, 60);
        let out = run(&FilterKind::DodgeBurn.look(2).unwrap(), &img);
        let spread = |im: &ImageE| {
            let m = mean(im, 3);
            im.data
                .iter()
                .map(|p| (crate::space::luma(*p) - m).abs())
                .sum::<f32>()
                / im.data.len() as f32
        };
        assert!(spread(&out) > spread(&img));
    }
}
