//! Vignette · `vignette` (BUILD_PLAN §6.59, guide p.324): the shared vignette shape of `azo-core`, applied
//! as a luminance multiplier in linear light (hue kept). No blend menu.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::vignette::Params;
use crate::space::{enc, fit, lin, lin3, luma, ImageE};
use crate::stats::Stats;
use azo_core::filters::vignette::{VignetteMap, VignetteParams};
use azo_core::presets::vignettes::VIGNETTES;

pub const INFO: FilterInfo = FilterInfo {
    id: "vignette",
    name: "Vignette",
    name_key: "filter.vignette",
    page: 324,
    blend_allowed: false,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Lens Darken Soft",
        "Lens Darken Strong",
        "Lens Lighten",
        "Square Darken",
        "Spotlight",
        "High-Key White",
    ],
};

/// Look `n` = the shared vignette preset `n + 1` ("Off" is not a look).
pub fn look(n: usize) -> Option<Params> {
    let v = VIGNETTES.get(n + 1)?;
    Some(Params {
        amount: v.amount,
        shape: v.shape,
        size: v.size,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let vp = VignetteParams {
        amount: (p.amount / 100.0).clamp(-1.0, 1.0),
        shape: p.shape,
        size: p.size,
        center: p.center,
    };
    vignette_image(img, &vp, ctx)
}

/// The shared vignette on an encoded image: the tone curve on the encoded luminance, the pixel scaled in
/// linear light (hue kept). Used by Vignette, the Film Looks and Old Photo.
pub fn vignette_image(img: &ImageE, vp: &VignetteParams, ctx: &FilterCtx) -> ImageE {
    let (w, h) = (img.w as usize, img.h as usize);
    let Some(map) = VignetteMap::new(vp, &ctx.canvas, w, h) else {
        return img.clone();
    };
    let mut out = img.clone();
    azo_core::par::for_each_row_mut(&mut out.data, w, |y, row| {
        for (x, px) in row.iter_mut().enumerate() {
            // The shared tone curve works on the encoded luminance; the pixel is scaled in linear light.
            let lp = lin3(*px);
            let yl = luma(lp);
            let l = enc(yl.clamp(0.0, 1.0));
            let l2 = map.tone(x, y, l);
            if l2 == l {
                continue;
            }
            let y2 = lin(l2.clamp(0.0, 1.0));
            *px = if yl > 1e-6 {
                fit(lp.map(|c| enc((c * y2 / yl).max(0.0))))
            } else {
                [l2.clamp(0.0, 1.0); 3]
            };
        }
    });
    out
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
    fn zero_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterParams::Vignette(Params::default()), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Vignette);
    }

    #[test]
    fn darkens_corners_and_keeps_hue() {
        let img = flat(60, 40, [0.7, 0.4, 0.2]);
        let out = run(&FilterKind::Vignette.look(1).unwrap(), &img);
        let (c, k) = (out.data[20 * 60 + 30], out.data[0]);
        assert!(luma(k) < luma(c));
        let h = |p: [f32; 3]| {
            let l = oklab(p);
            chroma_hue(l[1], l[2]).1
        };
        assert!(hue_diff(h(k), h(img.data[0])).abs() < 2.0);
    }
}
