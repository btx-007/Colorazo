//! Global Adjustments · `global` (BUILD_PLAN §6.29, guide pp. 298–300).
//!
//! 1. Tone, on Oklab L with the shared tools of `azo-core`: brightness, contrast (pivot 0.5), structure,
//!    shadows. Hue and chroma are kept.
//! 2. Colour, per pixel: contrast's saturation part `sat(1 + 0.3·tc)`, saturation `sat(1 + ts)`, warmth
//!    `warm(tw)`, red / green / blue channel gains `1 + 0.25·t` in linear light with the luminance kept,
//!    hue rotation in Oklab; then `fit`.
//!
//! The contrast pivot is fixed at 0.5 (Silverazo measures the mean): no whole-image statistics, so the
//! filter is plug-in safe and tiles need nothing measured (`docs/tuning.md`).

use super::{on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::global::Params;
use crate::space::{fit, gain_keep_luminance, map_image, rotate_hue, sat, warm, ImageE};
use crate::stats::Stats;
use azo_core::filters::basic::{self, Band, StructureParams};
use azo_core::local::field::Field;

pub const INFO: FilterInfo = FilterInfo {
    id: "global",
    name: "Global Adjustments",
    name_key: "filter.global",
    page: 298,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Neutral", "Pop", "Matte"],
};

/// Pivot of the contrast curve on Oklab L.
pub const CONTRAST_PIVOT: f32 = 0.5;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            contrast: 25.0,
            saturation: 20.0,
            structure: 15.0,
            ..d
        },
        2 => Params {
            contrast: -20.0,
            shadow: 30.0,
            saturation: -15.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    if p.is_identity() {
        return img.clone();
    }
    let t = |v: f32| v / 100.0;
    let mut cur =
        if p.brightness != 0.0 || p.contrast != 0.0 || p.structure != 0.0 || p.shadow != 0.0 {
            on_l(img, |l| {
                basic::brightness(l, &Field::constant(t(p.brightness)));
                basic::contrast(l, &Field::constant(t(p.contrast)), CONTRAST_PIVOT);
                if p.structure != 0.0 {
                    basic::structure(
                        l,
                        &StructureParams {
                            structure: Field::constant(t(p.structure)),
                            highlights: 0.0,
                            midtones: 0.0,
                            shadows: 0.0,
                            fine: Field::constant(0.0),
                            scale: ctx.scale,
                            radii: ctx.radii,
                        },
                    );
                }
                basic::tone_band(l, Band::Shadows, &Field::constant(t(p.shadow)));
            })
        } else {
            img.clone()
        };
    let colour = p.contrast != 0.0
        || p.saturation != 0.0
        || p.warmth != 0.0
        || p.red != 0.0
        || p.green != 0.0
        || p.blue != 0.0
        || p.hue != 0.0;
    if colour {
        let k_sat = (1.0 + 0.3 * t(p.contrast)) * (1.0 + t(p.saturation));
        let gains = [p.red, p.green, p.blue].map(|v| 1.0 + 0.25 * t(v));
        let rgb = gains != [1.0; 3];
        cur = map_image(&cur, |px| {
            let mut q = fit(sat(px, k_sat));
            q = warm(q, t(p.warmth));
            if rgb {
                q = gain_keep_luminance(q, gains);
            }
            fit(rotate_hue(q, p.hue))
        });
    }
    cur
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

/// Structure blurs with σ = 0.6 % of S; 2σ.
pub fn reach_pct(p: &Params) -> f32 {
    if p.structure != 0.0 {
        1.2
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::{chroma_hue, hsv, luma, oklab};

    fn with(f: impl FnOnce(&mut Params)) -> FilterParams {
        let mut p = Params::default();
        f(&mut p);
        FilterParams::Global(p)
    }

    #[test]
    fn neutral_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterKind::Global.look(0).unwrap(), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Global);
    }

    #[test]
    fn sliders_go_the_right_way() {
        let img = photo(40, 30);
        assert!(mean(&run(&with(|p| p.brightness = 50.0), &img), 3) > mean(&img, 3));
        assert!(mean(&run(&with(|p| p.brightness = -50.0), &img), 3) < mean(&img, 3));
        let s = |im: &ImageE| im.data.iter().map(|p| hsv(*p).1).sum::<f32>();
        assert!(s(&run(&with(|p| p.saturation = 50.0), &img)) > s(&img));
        // −100 saturation = grey.
        let grey = run(&with(|p| p.saturation = -100.0), &img);
        assert!(grey
            .data
            .iter()
            .all(|p| (p[0] - p[1]).abs() < 1e-5 && (p[1] - p[2]).abs() < 1e-5));
        let warmer = run(&with(|p| p.warmth = 80.0), &img);
        assert!(mean(&warmer, 0) - mean(&warmer, 2) > mean(&img, 0) - mean(&img, 2));
        let redder = run(&with(|p| p.red = 80.0), &img);
        assert!(mean(&redder, 0) > mean(&img, 0));
        let lifted = run(&with(|p| p.shadow = 80.0), &img);
        assert!(mean(&lifted, 3) > mean(&img, 3));
    }

    #[test]
    fn hue_rotation_turns_blue_toward_magenta() {
        let blue = flat(2, 2, [0.2, 0.4, 0.9]);
        let h = |p: [f32; 3]| {
            let l = oklab(p);
            chroma_hue(l[1], l[2]).1
        };
        let out = run(&with(|p| p.hue = 30.0), &blue).data[0];
        let d = crate::space::hue_diff(h(out), h(blue.data[0]));
        assert!(d > 20.0, "{d}");
        assert!((luma(out) - luma(blue.data[0])).abs() < 0.1);
    }
}
