//! Two-Color Custom · `bicolor_custom` (BUILD_PLAN §6.3, guide p.275): the Two-Color Filter with two chosen
//! hues; strength 0..100 % = colour saturation 0..0.8.

use super::bicolor::two_colors;
use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::bicolor_custom::Params;
use crate::space::{hue_rgb, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "bicolor_custom",
    name: "Two-Color Custom",
    name_key: "filter.bicolor_custom",
    page: 275,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Blue/Amber", "Rose/Gold", "Teal/Orange"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            upper_hue: 330.0,
            lower_hue: 45.0,
            ..d
        },
        2 => Params {
            upper_hue: 185.0,
            lower_hue: 25.0,
            strength: 60.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    if p.strength == 0.0 {
        return img.clone();
    }
    let s = 0.8 * p.strength / 100.0;
    let g = p.gradient.gradient(&ctx.canvas);
    two_colors(img, &g, hue_rgb(p.upper_hue, s), hue_rgb(p.lower_hue, s))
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
        assert_eq!(run(&FilterParams::BicolorCustom(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::BicolorCustom);
    }
}
