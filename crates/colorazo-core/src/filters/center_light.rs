//! Center Light · `center_light` (BUILD_PLAN §6.16, guide p.290).
//!
//! `r` = the shared vignette shape of `azo-core` (0 in the centre area, 1 at the edges; circle → rectangle);
//! on Oklab L: `L' = L + 0.4·(tc·(1 − r) + tb·r)`, hue and chroma kept.

use super::{on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::center_light::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::filters::vignette::{VignetteMap, VignetteParams};

pub const INFO: FilterInfo = FilterInfo {
    id: "center_light",
    name: "Center Light",
    name_key: "filter.center_light",
    page: 290,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Lighten Center", "Darken Center", "Spotlight"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            center_brightness: -30.0,
            border_brightness: 25.0,
            ..d
        },
        2 => Params {
            center_size: 30.0,
            center_brightness: 35.0,
            border_brightness: -70.0,
            ..d
        },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tc, tb) = (p.center_brightness / 100.0, p.border_brightness / 100.0);
    if tc == 0.0 && tb == 0.0 {
        return img.clone();
    }
    // A full-strength darkening vignette maps L = 1 to 1 − r, which gives the shared shape r.
    let vp = VignetteParams {
        amount: -1.0,
        shape: p.shape,
        size: p.center_size,
        center: p.center,
    };
    let w = img.w as usize;
    let Some(map) = VignetteMap::new(&vp, &ctx.canvas, w, img.h as usize) else {
        return img.clone();
    };
    on_l(img, |l| {
        azo_core::par::for_each_row_mut(&mut l.data, w, |y, row| {
            for (x, v) in row.iter_mut().enumerate() {
                let r = 1.0 - map.tone(x, y, 1.0);
                *v = (*v + 0.4 * (tc * (1.0 - r) + tb * r)).clamp(0.0, 1.0);
            }
        });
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
    use crate::space::luma;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            center_brightness: 0.0,
            border_brightness: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::CenterLight(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::CenterLight);
    }

    #[test]
    fn centre_brighter_than_corners() {
        let img = flat(60, 40, [0.4, 0.4, 0.4]);
        let out = run(&FilterKind::CenterLight.look(0).unwrap(), &img);
        let (c, k) = (out.data[20 * 60 + 30], out.data[0]);
        assert!(luma(c) > 0.4 && luma(k) < 0.4, "{c:?} {k:?}");
    }
}
