//! Film Grain · `film_grain` (BUILD_PLAN §6.24, guide p.294): the shared "original grain" engine of
//! `azo-core` on Oklab L; Color Grain adds independent grain to Oklab a and b at `0.3 · color/100` of the
//! grain's strength.

use super::{add_grain, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::film_grain::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::filters::grain::{GrainLayer, ORIGINAL_SEED};

pub const INFO: FilterInfo = FilterInfo {
    id: "film_grain",
    name: "Film Grain",
    name_key: "filter.film_grain",
    page: 294,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Fine", "Medium", "Coarse", "Color Grain"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            grain_per_pixel: 150.0,
            ..d
        },
        2 => Params {
            grain_per_pixel: 60.0,
            hardness: 60.0,
            ..d
        },
        3 => Params {
            grain_per_pixel: 200.0,
            color_grain: 60.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    match GrainLayer::original(p.grain_per_pixel, p.hardness, ORIGINAL_SEED ^ ctx.seed) {
        Some(layer) => add_grain(img, &layer, 0.3 * p.color_grain / 100.0, ctx),
        None => img.clone(),
    }
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

/// The grain noise is computed with its own margin, so tiles need none.
pub fn reach_pct(_p: &Params) -> f32 {
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::oklab;

    #[test]
    fn finest_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            grain_per_pixel: 500.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::FilmGrain(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::FilmGrain);
    }

    #[test]
    fn color_grain_moves_chroma_only_when_asked() {
        let img = flat(48, 32, [0.5, 0.5, 0.5]);
        let grey = run(&FilterKind::FilmGrain.look(1).unwrap(), &img);
        let max_ab = |im: &ImageE| {
            im.data
                .iter()
                .map(|p| {
                    let l = oklab(*p);
                    l[1].abs().max(l[2].abs())
                })
                .fold(0.0f32, f32::max)
        };
        assert!(max_ab(&grey) < 2e-3, "{}", max_ab(&grey));
        assert!(max_diff(&grey, &img) > 0.01);
        let colour = run(&FilterKind::FilmGrain.look(3).unwrap(), &img);
        assert!(max_ab(&colour) > 2e-3);
    }
}
