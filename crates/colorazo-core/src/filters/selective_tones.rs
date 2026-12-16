//! Selective Tones · `selective_tones` (BUILD_PLAN §6.54, guide p.321): the shared selective tones of
//! `azo-core` (highlights, midtones, shadows, blacks) on Oklab L; hue and chroma are kept.

use super::{on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::selective_tones::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::filters::selective_tones::{self as st, SelectiveTonesParams};
use azo_core::local::field::Field;

pub const INFO: FilterInfo = FilterInfo {
    id: "selective_tones",
    name: "Selective Tones",
    name_key: "filter.selective_tones",
    page: 321,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Neutral", "Open Shadows", "Punchy"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            shadows: 40.0,
            highlights: -30.0,
            ..d
        },
        2 => Params {
            highlights: 20.0,
            blacks: -20.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    if p.is_identity() {
        return img.clone();
    }
    let f = |v: f32| Field::constant(v / 100.0);
    let sp = SelectiveTonesParams {
        highlights: f(p.highlights),
        midtones: f(p.midtones),
        shadows: f(p.shadows),
        blacks: f(p.blacks),
    };
    on_l(img, |l| st::apply(l, &sp))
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
    use crate::space::{chroma_hue, hue_diff, oklab};

    #[test]
    fn neutral_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterKind::SelectiveTones.look(0).unwrap(), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::SelectiveTones);
    }

    #[test]
    fn shadows_lift_and_hue_is_kept() {
        let img = photo(40, 30);
        let p = Params {
            shadows: 80.0,
            ..Params::default()
        };
        let out = run(&FilterParams::SelectiveTones(p), &img);
        assert!(mean(&out, 3) > mean(&img, 3));
        for (a, b) in img.data.iter().zip(&out.data) {
            let (ca, ha) = {
                let l = oklab(*a);
                chroma_hue(l[1], l[2])
            };
            let (cb, hb) = {
                let l = oklab(*b);
                chroma_hue(l[1], l[2])
            };
            if ca > 0.05 && cb > 0.05 {
                assert!(hue_diff(ha, hb).abs() < 3.0, "{a:?} → {b:?}");
            }
        }
    }
}
