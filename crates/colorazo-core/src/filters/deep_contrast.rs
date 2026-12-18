//! Deep Contrast · `deep_contrast` (BUILD_PLAN §6.15, guide p.289).
//!
//! On Oklab L: structure σ 0.6 % with amount `td`, plus σ 3 % with amount `0.5·tk`; then `L' = L^(1 + 0.4·tk)`
//! (denser darks); then saturation and brightness.

use super::{brighten, on_l, saturate, structure_at, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::deep_contrast::Params;
use crate::space::ImageE;
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "deep_contrast",
    name: "Deep Contrast",
    name_key: "filter.deep_contrast",
    page: 289,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Gritty", "Gentle"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            detail: 80.0,
            dark_contrast: 70.0,
            ..d
        },
        2 => Params {
            detail: 30.0,
            dark_contrast: 30.0,
            saturation: 0.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (td, tk) = (p.detail / 100.0, p.dark_contrast / 100.0);
    let cur = if td == 0.0 && tk == 0.0 {
        img.clone()
    } else {
        on_l(img, |l| {
            structure_at(l, td, 0.6, ctx.radii);
            structure_at(l, 0.5 * tk, 3.0, ctx.radii);
            if tk > 0.0 {
                let pw = crate::space::PowP::new(1.0 + 0.4 * tk);
                for v in &mut l.data {
                    *v = pw.at(*v);
                }
            }
        })
    };
    brighten(saturate(cur, p.saturation), p.brightness)
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    let mut r = 0.0;
    if p.detail > 0.0 {
        r += 1.2;
    }
    if p.dark_contrast > 0.0 {
        r += 6.0;
    }
    r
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
            detail: 0.0,
            dark_contrast: 0.0,
            saturation: 0.0,
            brightness: 0.0,
        };
        assert_eq!(run(&FilterParams::DeepContrast(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::DeepContrast);
    }

    #[test]
    fn darkens() {
        let img = photo(60, 40);
        let out = run(&FilterKind::DeepContrast.look(1).unwrap(), &img);
        assert!(mean(&out, 3) < mean(&img, 3));
    }
}
