//! Blur Vignette · `blur_vignette` (BUILD_PLAN §6.60, guide p.325). No blend menu.
//!
//! `r` = the shared vignette shape (0 in the centre area, 1 at the edges), its transition shaped by
//! `r^(0.25 + 1.5·tt)` (50 = the shared transition); `B = blur(p, (0.5 + 4.5·ts) %)` in linear light;
//! `out = lerp(p, B, r)`.

use super::{blur_rgb, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::blur_vignette::Params;
use crate::space::{enc3, fit, lin3, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::filters::vignette::{VignetteMap, VignetteParams};
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "blur_vignette",
    name: "Blur Vignette",
    name_key: "filter.blur_vignette",
    page: 325,
    blend_allowed: false,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Strong", "Small Centre"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            strength: 80.0,
            ..d
        },
        2 => Params { size: 30.0, ..d },
        _ => return None,
    })
}

pub fn sigma_pct(p: &Params) -> f32 {
    0.5 + 4.5 * p.strength / 100.0
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    if p.strength == 0.0 {
        return img.clone();
    }
    let vp = VignetteParams {
        amount: -1.0,
        shape: p.shape,
        size: p.size,
        center: p.center,
    };
    let w = img.w as usize;
    let Some(map) = VignetteMap::new(&vp, &ctx.canvas, w, img.h as usize) else {
        return img.clone();
    };
    let pw = crate::space::PowP::new(0.25 + 1.5 * p.transition / 100.0);
    let b = blur_rgb(&to_linear(img), sigma_pct(p), ctx.radii);
    let mut out = img.clone();
    for (i, px) in out.data.iter_mut().enumerate() {
        let r = (1.0 - map.tone(i % w, i / w, 1.0)).clamp(0.0, 1.0);
        if r == 0.0 {
            continue;
        }
        let r = pw.at(r);
        let (a, bb) = (lin3(*px), b.data[i]);
        *px = fit(enc3([0, 1, 2].map(|k| lerp(a[k], bb[k], r))));
    }
    out
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    2.0 * sigma_pct(p)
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
        assert_eq!(run(&FilterParams::BlurVignette(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::BlurVignette);
    }

    #[test]
    fn centre_sharp_and_edges_soft() {
        let img = photo(80, 60);
        let out = run(&FilterKind::BlurVignette.look(1).unwrap(), &img);
        assert_eq!(out.data[30 * 80 + 40], img.data[30 * 80 + 40]);
        assert_ne!(out.data[1], img.data[1]);
    }
}
