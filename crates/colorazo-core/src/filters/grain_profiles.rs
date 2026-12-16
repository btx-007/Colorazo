//! Grain Profiles · `grain_profiles` (BUILD_PLAN §6.25, guide pp. 294–295): the shared grain profiles of
//! `azo-core` on Oklab L. Colour profiles also add chroma grain at 30 %. Grain only: no colour or contrast
//! change.

use super::{add_grain, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::grain_profiles::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use alloc::string::ToString;
use azo_core::filters::grain::{GrainLayer, FILM_SEED};
use azo_core::presets::any_grain_profile;

pub const INFO: FilterInfo = FilterInfo {
    id: "grain_profiles",
    name: "Grain Profiles",
    name_key: "filter.grain_profiles",
    page: 294,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Color Neg 400", "Slide 100", "Color Neg 1600"],
};

/// Chroma grain of the colour profiles, as a share of the profile's grain strength.
pub const COLOR_CHROMA: f32 = 0.3;

pub fn look(n: usize) -> Option<Params> {
    let profile = ["color_neg_400", "slide_100", "color_neg_1600"].get(n)?;
    Some(Params {
        profile: profile.to_string(),
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let Some((prof, is_color)) = any_grain_profile(&p.profile) else {
        return img.clone();
    };
    if p.intensity <= 0.0 {
        return img.clone();
    }
    let layer = GrainLayer {
        sigma: prof.size_px * p.grain_size,
        amplitude: prof.amplitude * p.intensity / 100.0,
        hardness: prof.hardness,
        clumping: prof.clumping,
        seed: FILM_SEED ^ ctx.seed,
    };
    add_grain(img, &layer, if is_color { COLOR_CHROMA } else { 0.0 }, ctx)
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
    fn original_is_identity() {
        let img = photo(40, 30);
        assert_eq!(
            run(&FilterParams::GrainProfiles(Params::default()), &img),
            img
        );
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::GrainProfiles);
    }

    #[test]
    fn grain_keeps_the_average() {
        let img = photo(80, 60);
        let out = run(&FilterKind::GrainProfiles.look(2).unwrap(), &img);
        assert!(max_diff(&out, &img) > 0.02);
        for c in 0..3 {
            assert!((mean(&out, c) - mean(&img, c)).abs() < 0.01);
        }
    }
}
