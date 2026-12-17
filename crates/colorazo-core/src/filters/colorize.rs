//! Colorize · `colorize` (BUILD_PLAN §6.10, guide p.287).
//!
//! `c = hue_rgb(h, tcs)`; `m = method(p, c)`; `out = lerp(p, m, tst)`; brightness and contrast on L.
//! Methods: Soft Light; Color (keep Oklab L, take a, b of the colour); Overlay; Multiply (by `c / Y(c)`, the
//! colour scaled to luma 1, so it tints without darkening); Screen.

use super::{brighten, contrast_l, on_l, FilterCtx};
use crate::blend::{overlay, screen, soft_light};
use crate::registry::FilterInfo;
use crate::settings::colorize::{Method, Params};
use crate::space::{fit, from_oklab, hue_rgb, luma, map_image, oklab, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "colorize",
    name: "Colorize",
    name_key: "filter.colorize",
    page: 287,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Warm Ink", "Cyan Night", "Copper", "Purple Haze", "Sepia"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            method: Method::Color,
            hue: 195.0,
            ..d
        },
        2 => Params {
            method: Method::Overlay,
            hue: 25.0,
            strength: 65.0,
            ..d
        },
        3 => Params {
            method: Method::Screen,
            hue: 280.0,
            strength: 35.0,
            ..d
        },
        4 => Params {
            method: Method::Color,
            hue: 35.0,
            color_saturation: 45.0,
            strength: 80.0,
            ..d
        },
        _ => return None,
    })
}

/// The colour `c` laid over pixel `p` by `method`.
pub fn lay(method: Method, p: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    match method {
        Method::SoftLight => [0, 1, 2].map(|k| soft_light(p[k], c[k])),
        Method::Color => {
            let [l, _, _] = oklab(p);
            let [_, a, b] = oklab(c);
            from_oklab([l, a, b])
        }
        Method::Overlay => [0, 1, 2].map(|k| overlay(p[k], c[k])),
        Method::Multiply => {
            let y = luma(c).max(1e-6);
            [0, 1, 2].map(|k| p[k] * c[k] / y)
        }
        Method::Screen => [0, 1, 2].map(|k| screen(p[k], c[k])),
    }
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    let mut cur = if tst == 0.0 {
        img.clone()
    } else {
        let c = hue_rgb(p.hue, p.color_saturation / 100.0);
        map_image(img, |px| {
            let m = fit(lay(p.method, px, c));
            fit([0, 1, 2].map(|k| lerp(px[k], m[k], tst)))
        })
    };
    if p.contrast != 0.0 {
        cur = on_l(&cur, |l| contrast_l(l, p.contrast));
    }
    brighten(cur, p.brightness)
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
        assert_eq!(run(&FilterParams::Colorize(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Colorize);
    }

    #[test]
    fn color_method_takes_the_hue() {
        let img = flat(2, 2, [0.4, 0.5, 0.6]);
        let p = FilterParams::Colorize(Params {
            method: Method::Color,
            hue: 30.0,
            strength: 100.0,
            ..Params::default()
        });
        let q = run(&p, &img).data[0];
        assert!(q[0] > q[2], "{q:?}");
    }
}
