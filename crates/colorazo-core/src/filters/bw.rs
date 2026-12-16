//! Black & White · `bw` (BUILD_PLAN §6.1, guide p.274).
//!
//! Grey `g` = the shared B&W conversion with colour filter of `azo-core` (hue + strength, the same formula as
//! Silverazo); then brightness and contrast with the shared tone helpers. Tonal Enhancer adds
//! `g += 0.25·(th·wH + tm·wM + ts·wS)`; Dynamic Contrast adds `g += 1.5·td·(g − blur(g, 2 %))`. Output `(g, g, g)`.
//! Only the chosen mode's extra sliders act.

use super::{contrast_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::bw::{Mode, Params};
use crate::space::{to_linear, w_h, w_m, w_s, ImageE};
use crate::stats::Stats;
use azo_core::filters::basic;
use azo_core::filters::bw::{self as conv, BwParams};
use azo_core::image::ImageF32;
use azo_core::local::field::Field;

pub const INFO: FilterInfo = FilterInfo {
    id: "bw",
    name: "Black & White",
    name_key: "filter.bw",
    page: 274,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Neutral",
        "Red Filter",
        "Yellow Filter",
        "Green Filter",
        "Strong Contrast",
        "Soft Tones",
    ],
};

/// Blur σ of Dynamic Contrast, % of the short side.
pub const DYNAMIC_SIGMA_PCT: f32 = 2.0;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            filter_hue: 0.0,
            filter_strength: 60.0,
            ..d
        },
        2 => Params {
            filter_hue: 55.0,
            filter_strength: 60.0,
            ..d
        },
        3 => Params {
            filter_hue: 120.0,
            filter_strength: 50.0,
            ..d
        },
        4 => Params {
            mode: Mode::DynamicContrast,
            dynamic: 70.0,
            contrast: 20.0,
            ..d
        },
        5 => Params {
            mode: Mode::TonalEnhancer,
            highlights: -20.0,
            shadows: 25.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let mut g = conv::apply(
        &to_linear(img),
        &BwParams {
            hue_deg: p.filter_hue,
            strength: Field::constant(p.filter_strength / 100.0),
            sensitivity: [0.0; 6],
        },
    );
    basic::brightness(&mut g, &Field::constant(p.brightness / 100.0));
    contrast_l(&mut g, p.contrast);
    match p.mode {
        Mode::Conversion => {}
        Mode::TonalEnhancer => {
            let (th, tm, ts) = (p.highlights / 100.0, p.midtones / 100.0, p.shadows / 100.0);
            if th != 0.0 || tm != 0.0 || ts != 0.0 {
                for v in &mut g.data {
                    *v = (*v + 0.25 * (th * w_h(*v) + tm * w_m(*v) + ts * w_s(*v))).clamp(0.0, 1.0);
                }
            }
        }
        Mode::DynamicContrast => {
            let td = p.dynamic / 100.0;
            if td > 0.0 {
                let blur = azo_core::blur::gaussian_blur(&g, ctx.radii.px(DYNAMIC_SIGMA_PCT, &g));
                for (v, b) in g.data.iter_mut().zip(&blur.data) {
                    *v = (*v + 1.5 * td * (*v - b)).clamp(0.0, 1.0);
                }
            }
        }
    }
    ImageF32 {
        w: g.w,
        h: g.h,
        data: g.data.iter().map(|&v| [v; 3]).collect(),
    }
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.mode == Mode::DynamicContrast && p.dynamic > 0.0 {
        2.0 * DYNAMIC_SIGMA_PCT
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::{enc, lin3, luma};

    #[test]
    fn neutral_is_the_luminance_in_grey() {
        let img = photo(40, 30);
        let out = run(&FilterKind::Bw.look(0).unwrap(), &img);
        for (a, b) in img.data.iter().zip(&out.data) {
            assert_eq!(b[0], b[1]);
            assert_eq!(b[1], b[2]);
            assert!((b[0] - enc(luma(lin3(*a)))).abs() < 1e-5);
        }
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Bw);
    }

    #[test]
    fn red_filter_lightens_red_and_darkens_blue() {
        let red = flat(2, 2, [0.8, 0.2, 0.15]);
        let blue = flat(2, 2, [0.15, 0.25, 0.8]);
        let neutral = FilterKind::Bw.look(0).unwrap();
        let rf = FilterKind::Bw.look(1).unwrap();
        assert!(run(&rf, &red).data[0][0] > run(&neutral, &red).data[0][0]);
        assert!(run(&rf, &blue).data[0][0] < run(&neutral, &blue).data[0][0]);
    }

    #[test]
    fn only_the_chosen_mode_acts() {
        let img = photo(40, 30);
        let base = run(&FilterKind::Bw.look(0).unwrap(), &img);
        // Tonal sliders are ignored in Conversion mode.
        let p = Params {
            shadows: 80.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Bw(p), &img), base);
        let p = Params {
            mode: Mode::TonalEnhancer,
            shadows: 80.0,
            ..Params::default()
        };
        assert!(mean(&run(&FilterParams::Bw(p), &img), 0) > mean(&base, 0));
    }
}
