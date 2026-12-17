//! Style Toner · `style_toner` (BUILD_PLAN §6.48, guide p.317).
//!
//! Split tint (the film model, [`split_tint`]) with the style's shadow and highlight hues at the variation's
//! amount, `sat(k)`, contrast on L; `out = lerp(p, result, tst)`.

use super::{contrast_l, on_l, split_tint, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::style_toner::{Params, Style, VARIATION_TINT};
use crate::space::{fit, map_image, sat, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "style_toner",
    name: "Style Toner",
    name_key: "filter.style_toner",
    page: 317,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Cool Steel",
        "Warm Gold",
        "Cyan Print",
        "Sepia Color",
        "Rose",
        "Teal Orange",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    Some(Params {
        style: *Style::ALL.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    if tst == 0.0 {
        return img.clone();
    }
    let (hs, hh, k, contrast) = p.style.recipe();
    let a = VARIATION_TINT[(p.variation.clamp(1, 4) - 1) as usize];
    let mut res = map_image(img, |px| fit(sat(split_tint(px, hs, a, hh, a), k)));
    if contrast != 0.0 {
        res = on_l(&res, |l| contrast_l(l, contrast));
    }
    for (q, o) in res.data.iter_mut().zip(&img.data) {
        *q = fit([0, 1, 2].map(|c| lerp(o[c], q[c], tst)));
    }
    res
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
        assert_eq!(run(&FilterParams::StyleToner(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::StyleToner);
    }

    #[test]
    fn teal_orange_splits() {
        let p = FilterParams::StyleToner(Params {
            style: Style::TealOrange,
            variation: 4,
            strength: 100.0,
        });
        let dark = run(&p, &flat(2, 2, [0.15, 0.15, 0.15])).data[0];
        let light = run(&p, &flat(2, 2, [0.85, 0.85, 0.85])).data[0];
        assert!(dark[2] > dark[0], "{dark:?}");
        assert!(light[0] > light[2], "{light:?}");
    }
}
