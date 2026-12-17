//! Color Grading · `color_grading` (BUILD_PLAN §6.8, guide pp. 279–286).
//!
//! In Oklab. Pivot `m = 0.5 − 0.25·tb`; weights `wS = 1 − smooth(0, m, L)`, `wH = smooth(m, 1, L)`,
//! `wM = clamp01(1 − ((L − m)/max(m, 1 − m))²)`, global weight 1. Each range r pushes `a, b` along the unit
//! direction of `hue_rgb(h_r, 1)` by `w_r·0.12·s_r` and `L` by `w_r·0.15·lum_r`. A range with saturation 0 adds no
//! colour; the balance only moves the three tonal ranges, so it does nothing with Global alone.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::color_grading::{Grade, Params};
use crate::space::{fit, from_oklab, hue_rgb, map_image, oklab, ImageE};
use crate::stats::Stats;
use azo_core::math::smooth;

pub const INFO: FilterInfo = FilterInfo {
    id: "color_grading",
    name: "Color Grading",
    name_key: "filter.color_grading",
    page: 279,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Warm Light",
        "Forest",
        "Cinema Teal",
        "Cinema Gold",
        "Deep Landscape",
        "Gentle Portrait",
        "Neutral",
    ],
};

/// Chroma of a range at 100 % saturation.
pub const MAX_CHROMA: f32 = 0.12;
/// Lightness change of a range at ±100 % luminance.
pub const MAX_LUMINANCE: f32 = 0.15;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    let g = Grade::hs;
    Some(match n {
        0 => Params {
            shadows: g(220.0, 15.0),
            midtones: g(35.0, 12.0),
            highlights: g(45.0, 18.0),
            ..d
        },
        1 => Params {
            shadows: g(150.0, 20.0),
            highlights: g(50.0, 15.0),
            ..d
        },
        2 => Params {
            shadows: g(190.0, 30.0),
            midtones: g(200.0, 8.0),
            highlights: g(35.0, 22.0),
            ..d
        },
        3 => Params {
            shadows: g(210.0, 20.0),
            midtones: g(40.0, 10.0),
            highlights: g(45.0, 30.0),
            balance: 20.0,
            ..d
        },
        4 => Params {
            global: g(30.0, 5.0),
            shadows: g(230.0, 25.0),
            midtones: g(110.0, 8.0),
            highlights: g(45.0, 15.0),
            ..d
        },
        5 => Params {
            global: g(25.0, 6.0),
            shadows: g(260.0, 10.0),
            midtones: g(25.0, 10.0),
            highlights: g(40.0, 12.0),
            ..d
        },
        6 => d,
        _ => return None,
    })
}

/// Unit Oklab (a, b) direction of hue `h` on the RGB colour wheel.
pub fn direction(h: f32) -> [f32; 2] {
    let [_, a, b] = oklab(hue_rgb(h, 1.0));
    let n = libm::sqrtf(a * a + b * b).max(1e-9);
    [a / n, b / n]
}

/// Weights (shadows, midtones, highlights) of lightness `l` for pivot `m`.
pub fn tonal_weights(l: f32, m: f32) -> [f32; 3] {
    let ws = 1.0 - smooth(0.0, m, l);
    let wh = smooth(m, 1.0, l);
    let d = (l - m) / m.max(1.0 - m);
    let wm = (1.0 - d * d).clamp(0.0, 1.0);
    [ws, wm, wh]
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ranges = [p.global, p.shadows, p.midtones, p.highlights];
    if ranges.iter().all(Grade::is_neutral) {
        return img.clone();
    }
    // Per range: colour push (a, b) and lightness push.
    let push = ranges.map(|r| {
        let [da, db] = direction(r.hue);
        let c = MAX_CHROMA * r.saturation / 100.0;
        [c * da, c * db, MAX_LUMINANCE * r.luminance / 100.0]
    });
    let m = 0.5 - 0.25 * p.balance / 100.0;
    map_image(img, |px| {
        let [l, a, b] = oklab(px);
        let [ws, wm, wh] = tonal_weights(l, m);
        let w = [1.0, ws, wm, wh];
        let mut lab = [l, a, b];
        for (wr, pr) in w.iter().zip(&push) {
            for k in 0..3 {
                lab[(k + 1) % 3] += wr * pr[k];
            }
        }
        fit(from_oklab(lab))
    })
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
    fn all_saturations_zero_is_identity() {
        let img = photo(40, 30);
        let mut p = FilterKind::ColorGrading.look(2).unwrap();
        let FilterParams::ColorGrading(q) = &mut p else {
            unreachable!()
        };
        for r in [
            &mut q.global,
            &mut q.shadows,
            &mut q.midtones,
            &mut q.highlights,
        ] {
            r.saturation = 0.0;
        }
        q.balance = 40.0;
        assert_eq!(run(&p, &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::ColorGrading);
    }

    #[test]
    fn balance_has_no_effect_with_global_only() {
        let img = photo(40, 30);
        let base = Params {
            global: Grade {
                hue: 200.0,
                saturation: 40.0,
                luminance: 20.0,
            },
            ..Params::default()
        };
        let a = run(&FilterParams::ColorGrading(base), &img);
        let b = run(
            &FilterParams::ColorGrading(Params {
                balance: 80.0,
                ..base
            }),
            &img,
        );
        assert_eq!(a, b);
        assert_ne!(a, img);
    }

    #[test]
    fn shadows_tint_the_darks_and_highlights_the_lights() {
        let p = FilterParams::ColorGrading(Params {
            shadows: Grade::hs(240.0, 50.0),
            highlights: Grade::hs(30.0, 50.0),
            ..Params::default()
        });
        let dark = run(&p, &flat(2, 2, [0.15, 0.15, 0.15])).data[0];
        let light = run(&p, &flat(2, 2, [0.85, 0.85, 0.85])).data[0];
        assert!(dark[2] > dark[0], "{dark:?}");
        assert!(light[0] > light[2], "{light:?}");
    }
}
