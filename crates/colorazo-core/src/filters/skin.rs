//! Skin Smoothing · `skin` (BUILD_PLAN §6.19, guide p.291). Works on any subject of the chosen colour (p.292).
//!
//! Colour weight `w = exp(−(Δab/σ)²)·smooth(0.02, 0.05, C)`, `σ = 0.015 + 0.06·reach` (Δab = Oklab distance to
//! the skin colour). Bands `b1 = blur(p, 0.15 %)`, `b2 = blur(p, 0.6 %)`, `b3 = blur(p, 2 %)` of the encoded
//! image; `d1 = p − b1`, `d2 = b1 − b2`, `d3 = b2 − b3`; `out = p − w·(t1·d1 + t2·d2 + t3·d3)`.

use super::{blur_rgb, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::skin::Params;
use crate::space::{fit, oklab, ImageE};
use crate::stats::Stats;
use azo_core::math::smooth;

pub const INFO: FilterInfo = FilterInfo {
    id: "skin",
    name: "Skin Smoothing",
    name_key: "filter.skin",
    page: 291,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Natural", "Strong", "Light"],
};

/// Blur σ of the three detail bands, % of the short side.
pub const BANDS_PCT: [f32; 3] = [0.15, 0.6, 2.0];

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    let (s, m, l) = match n {
        0 => return Some(d),
        1 => (75.0, 75.0, 20.0),
        2 => (30.0, 20.0, 0.0),
        _ => return None,
    };
    Some(Params {
        small_details: s,
        medium_details: m,
        large_details: l,
        ..d
    })
}

/// How much a pixel counts as skin.
pub fn skin_weight(p: [f32; 3], skin: [f32; 2], reach: f32) -> f32 {
    let [_, a, b] = oklab(p);
    let sigma = 0.015 + 0.06 * reach;
    let (da, db) = (a - skin[0], b - skin[1]);
    let d2 = (da * da + db * db) / (sigma * sigma);
    libm::expf(-d2) * smooth(0.02, 0.05, libm::sqrtf(a * a + b * b))
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let t = [p.small_details, p.medium_details, p.large_details].map(|v| v / 100.0);
    if t.iter().all(|v| *v == 0.0) {
        return img.clone();
    }
    let top = if t[2] > 0.0 { 3 } else { 2 };
    let bands: alloc::vec::Vec<_> = BANDS_PCT[..top]
        .iter()
        .map(|s| blur_rgb(img, *s, ctx.radii))
        .collect();
    let reach = p.color_reach / 100.0;
    let mut out = img.clone();
    for (i, px) in out.data.iter_mut().enumerate() {
        let w = skin_weight(*px, p.skin_color, reach);
        if w < 1e-4 {
            continue;
        }
        let b1 = bands[0].data[i];
        let b2 = bands[1].data[i];
        let q = [0, 1, 2].map(|k| {
            let mut d = t[0] * (px[k] - b1[k]) + t[1] * (b1[k] - b2[k]);
            if top == 3 {
                d += t[2] * (b2[k] - bands[2].data[i][k]);
            }
            px[k] - w * d
        });
        *px = fit(q);
    }
    out
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.large_details > 0.0 {
        2.0 * BANDS_PCT[2]
    } else {
        2.0 * BANDS_PCT[1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::hue_rgb;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            small_details: 0.0,
            medium_details: 0.0,
            large_details: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Skin(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Skin);
    }

    /// Noisy skin gets smoother; noisy blue is left alone.
    #[test]
    fn smooths_skin_only() {
        let noisy = |c: [f32; 3]| {
            let mut im = flat(600, 400, c);
            for (i, px) in im.data.iter_mut().enumerate() {
                let n = if (i * 7919) % 5 < 2 { 0.03 } else { -0.02 };
                *px = px.map(|v| v + n);
            }
            im
        };
        let tex = |im: &ImageE| {
            im.data
                .windows(2)
                .map(|w| (w[1][0] - w[0][0]).abs())
                .sum::<f32>()
        };
        // Large enough that the finest band (0.15 % of the short side) is more than a pixel wide.
        let skin = noisy(hue_rgb(25.0, 0.45));
        let out = run(&FilterKind::Skin.look(1).unwrap(), &skin);
        assert!(tex(&out) < 0.7 * tex(&skin));
        let blue = noisy([0.2, 0.3, 0.7]);
        assert!(max_diff(&run(&FilterKind::Skin.look(1).unwrap(), &blue), &blue) < 1e-3);
    }
}
