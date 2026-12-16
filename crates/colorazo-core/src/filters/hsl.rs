//! HSL · `hsl` (BUILD_PLAN §6.35, guide pp. 304–310).
//!
//! Channel weights from the HSV hue `h`: `w_c = trapezoid_c(h) · smooth(0.05, 0.2, s)` (greys are not hit).
//! In Oklab (L, C, hue H):
//! * `H' = H + Σ w_c · (Δh_c + u_c · (centre_c − h))` (Δh_c = hue/100 · 30°; uniformity u_c > 0 pulls the
//!   range's hues toward its centre, < 0 pushes them apart);
//! * `C' = C · (1 + Σ w_c · ts_c)`;
//! * `L' = L + Σ w_c · 0.2 · tl_c · min(1, C / 0.15)` (lightness changes only where there is colour).
//!
//! Then the Global channel: hue rotation, `sat(1 + ts)`, vibrancy (§6.5); `fit`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::hsl::{Params, CHANNELS, HUE_SHIFT_DEG};
use crate::space::{
    ab_of, chroma_hue, colour_weight, fit, from_oklab, hsv, hue_diff, map_image, oklab, rotate_hue,
    sat, vibrance, ImageE,
};
use crate::stats::Stats;
use azo_core::local::mask::hue_trapezoid;

pub const INFO: FilterInfo = FilterInfo {
    id: "hsl",
    name: "HSL",
    name_key: "filter.hsl",
    page: 304,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Neutral",
        "Blue Sky",
        "Warm Skin",
        "Muted Greens",
        "Vibrant",
    ],
};

/// Channel index by name ("Blue" → 5).
fn ch(name: &str) -> usize {
    CHANNELS.iter().position(|c| c.0 == name).unwrap_or(0)
}

pub fn look(n: usize) -> Option<Params> {
    let mut p = Params::default();
    match n {
        0 => {}
        1 => {
            let b = &mut p.channels[ch("Blue")];
            b.saturation = 30.0;
            b.luminance = -20.0;
        }
        2 => {
            let o = &mut p.channels[ch("Orange")];
            o.hue = -10.0;
            o.saturation = -10.0;
            o.uniformity = 40.0;
        }
        3 => {
            p.channels[ch("Green")].saturation = -40.0;
            p.channels[ch("Yellow")].saturation = -20.0;
        }
        4 => p.global.vibrancy = 40.0,
        _ => return None,
    }
    Some(p)
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    if p.is_identity() {
        return img.clone();
    }
    let active: alloc::vec::Vec<_> = p.channels.iter().filter(|c| !c.is_neutral()).collect();
    let g = p.global;
    map_image(img, |px| {
        let mut q = px;
        if !active.is_empty() {
            let (h, s, _) = hsv(px);
            let cw = colour_weight(s);
            if cw > 0.0 {
                let (mut dh, mut ds, mut dl) = (0.0f32, 0.0f32, 0.0f32);
                let [l, a, b] = oklab(px);
                let (c, hue) = chroma_hue(a, b);
                for chn in &active {
                    let w = hue_trapezoid(&chn.range, h) * cw;
                    if w == 0.0 {
                        continue;
                    }
                    dh += w
                        * (chn.hue / 100.0 * HUE_SHIFT_DEG
                            + chn.uniformity / 100.0 * hue_diff(chn.centre(), h));
                    ds += w * chn.saturation / 100.0;
                    dl += w * 0.2 * chn.luminance / 100.0 * (c / 0.15).min(1.0);
                }
                if dh != 0.0 || ds != 0.0 || dl != 0.0 {
                    let (a2, b2) = ab_of((c * (1.0 + ds)).max(0.0), hue + dh);
                    q = fit(from_oklab([l + dl, a2, b2]));
                }
            }
        }
        if g.hue != 0.0 {
            q = fit(rotate_hue(q, g.hue));
        }
        if g.saturation != 0.0 {
            q = fit(sat(q, 1.0 + g.saturation / 100.0));
        }
        if g.vibrancy != 0.0 {
            q = fit(vibrance(q, g.vibrancy / 100.0));
        }
        q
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
    fn neutral_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterKind::Hsl.look(0).unwrap(), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Hsl);
    }

    #[test]
    fn a_channel_hits_its_colour_and_spares_the_others() {
        let mut p = Params::default();
        p.channels[ch("Blue")].saturation = -100.0;
        let p = FilterParams::Hsl(p);
        let blue = flat(2, 2, crate::space::hue_rgb(240.0, 0.8));
        let red = flat(2, 2, crate::space::hue_rgb(0.0, 0.8));
        let grey = flat(2, 2, [0.4; 3]);
        let c = |im: &ImageE| {
            let l = oklab(im.data[0]);
            chroma_hue(l[1], l[2]).0
        };
        assert!(c(&run(&p, &blue)) < 0.2 * c(&blue));
        assert_eq!(run(&p, &red), red);
        assert_eq!(run(&p, &grey), grey);
    }

    #[test]
    fn uniformity_pulls_hues_together() {
        let mut p = Params::default();
        p.channels[ch("Orange")].uniformity = 100.0;
        let p = FilterParams::Hsl(p);
        let hue = |im: &ImageE| hsv(im.data[0]).0;
        let a = flat(1, 1, crate::space::hue_rgb(20.0, 0.8));
        let b = flat(1, 1, crate::space::hue_rgb(40.0, 0.8));
        let (ha, hb) = (hue(&run(&p, &a)), hue(&run(&p, &b)));
        assert!((hb - ha).abs() < 20.0 - 3.0, "{ha} {hb}");
    }
}
