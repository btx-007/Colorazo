//! Paper & Ink · `paper_ink` (BUILD_PLAN §6.40, guide p.313).
//!
//! `g = Y(p)`; `toned = lerp(ink·g·2, mix(white, paper, 0.5), g)` (ink = `hue_rgb(hs, ss)`, paper =
//! `hue_rgb(hp, sp)`) at the original Oklab L, keeping 30 % of the original chroma; `out = lerp(p, toned, tst)`;
//! then brightness and contrast on L.

use super::{brighten, contrast_l, on_l, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::paper_ink::{Params, Style};
use crate::space::{fit, from_oklab, hue_rgb, luma, map_image, oklab, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "paper_ink",
    name: "Paper & Ink",
    name_key: "filter.paper_ink",
    page: 313,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Warm Paper",
        "Cool Paper",
        "Brown Ink",
        "Blue Ink",
        "Green Ink",
        "Plum",
    ],
};

/// Share of the original chroma that is kept.
pub const KEEP_CHROMA: f32 = 0.3;

pub fn look(n: usize) -> Option<Params> {
    Some(Params {
        style: *Style::ALL.get(n)?,
        ..Params::default()
    })
}

/// The inked pixel (before the strength mix).
pub fn ink(px: [f32; 3], style: Style) -> [f32; 3] {
    let (hs, ss, hp, sp) = style.colours();
    let ink = hue_rgb(hs, ss);
    let paper = hue_rgb(hp, sp).map(|v| lerp(1.0, v, 0.5));
    let g = luma(px).clamp(0.0, 1.0);
    let t = [0, 1, 2].map(|k| lerp(ink[k] * g * 2.0, paper[k], g));
    let [l0, a0, b0] = oklab(px);
    let [_, a, b] = oklab(fit(t));
    fit(from_oklab([
        l0,
        lerp(a, a0, KEEP_CHROMA),
        lerp(b, b0, KEEP_CHROMA),
    ]))
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    let mut cur = if tst == 0.0 {
        img.clone()
    } else {
        map_image(img, |px| {
            let t = ink(px, p.style);
            fit([0, 1, 2].map(|k| lerp(px[k], t[k], tst)))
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
        assert_eq!(run(&FilterParams::PaperInk(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::PaperInk);
    }

    #[test]
    fn blue_ink_tints_the_darks_blue() {
        let p = FilterParams::PaperInk(Params {
            style: Style::BlueInk,
            strength: 100.0,
            ..Params::default()
        });
        let q = run(&p, &flat(2, 2, [0.25, 0.25, 0.25])).data[0];
        assert!(q[2] > q[0], "{q:?}");
    }
}
