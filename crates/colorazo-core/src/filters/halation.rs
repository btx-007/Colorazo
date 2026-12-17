//! Halation · `halation` (BUILD_PLAN §6.34, guide pp. 302–303).
//!
//! In linear light: threshold `th = 0.95 − 0.75·tsen` (0 ⇒ only the brightest pixels); `m = smooth(th, th + 0.1,
//! Y)`; `H = blur(m·p, (0.2 + 6·tsp) %)`; edge softness `H = lerp(H, blur(H, 2σ), tb)`; tint `k = hue_rgb(h, 0.8)`
//! with colorization, else `(1.0, 0.35, 0.2)`; gain `0.5 + 1.5·tg`; `out = 1 − (1 − p)(1 − ti·gain·H·k)`.

use super::{blur_rgb, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::halation::Params;
use crate::space::{enc3, fit, hue_rgb, lin3, luma, to_linear, ImageE};
use crate::stats::Stats;
use azo_core::math::{lerp, smooth};

pub const INFO: FilterInfo = FilterInfo {
    id: "halation",
    name: "Halation",
    name_key: "filter.halation",
    page: 302,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Classic", "Soft Bloom", "Green Halo", "Off"],
};

/// The halo colour without colorization (red-orange, as on film).
pub const FILM_HALO: [f32; 3] = [1.0, 0.35, 0.2];

pub fn look(n: usize) -> Option<Params> {
    let l = |i, s, se, b, g, h| Params {
        intensity: i,
        spread: s,
        sensitivity: se,
        blur: b,
        glow: g,
        colorization: true,
        hue: h,
    };
    Some(match n {
        0 => l(24.0, 22.0, 76.0, 0.0, 0.0, 342.0),
        1 => l(53.0, 44.0, 23.0, 30.0, 14.0, 360.0),
        2 => l(50.0, 64.0, 7.0, 53.0, 33.0, 123.0),
        3 => Params::default(),
        _ => return None,
    })
}

pub fn sigma_pct(p: &Params) -> f32 {
    0.2 + 6.0 * p.spread / 100.0
}

/// Threshold on linear luminance.
pub fn threshold(p: &Params) -> f32 {
    0.95 - 0.75 * p.sensitivity / 100.0
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ti = p.intensity / 100.0;
    if ti == 0.0 {
        return img.clone();
    }
    let th = threshold(p);
    let lin = to_linear(img);
    let mut src = lin.clone();
    let mut any = false;
    for px in &mut src.data {
        let m = smooth(th, th + 0.1, luma(*px));
        any |= m > 0.0;
        *px = px.map(|v| v * m);
    }
    if !any {
        return img.clone();
    }
    let s = sigma_pct(p);
    let mut h = blur_rgb(&src, s, ctx.radii);
    let tb = p.blur / 100.0;
    if tb > 0.0 {
        let h2 = blur_rgb(&h, 2.0 * s, ctx.radii);
        for (a, b) in h.data.iter_mut().zip(&h2.data) {
            *a = [0, 1, 2].map(|k| lerp(a[k], b[k], tb));
        }
    }
    let tint = if p.colorization {
        lin3(hue_rgb(p.hue, 0.8))
    } else {
        FILM_HALO
    };
    let gain = ti * (0.5 + 1.5 * p.glow / 100.0);
    let mut out = img.clone();
    for (i, px) in out.data.iter_mut().enumerate() {
        let hv = h.data[i];
        if hv.iter().all(|v| *v == 0.0) {
            continue;
        }
        let a = lin.data[i];
        *px = fit(enc3([0, 1, 2].map(|k| {
            1.0 - (1.0 - a[k]) * (1.0 - (gain * hv[k] * tint[k]).clamp(0.0, 1.0))
        })));
    }
    out
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.intensity == 0.0 {
        0.0
    } else if p.blur > 0.0 {
        6.0 * sigma_pct(p)
    } else {
        2.0 * sigma_pct(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};

    #[test]
    fn off_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterKind::Halation.look(3).unwrap(), &img), img);
        assert_eq!(run(&FilterParams::Halation(Params::default()), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Halation);
    }

    /// BUILD_PLAN §12 phase 4: with sensitivity 0 only pixels above the threshold (and their halo) are touched;
    /// an image with nothing above it is unchanged.
    #[test]
    fn sensitivity_zero_only_touches_pixels_above_the_threshold() {
        let p = FilterParams::Halation(Params {
            intensity: 80.0,
            spread: 30.0,
            sensitivity: 0.0,
            ..Params::default()
        });
        // Brightest linear luminance 0.9 < 0.95: nothing happens.
        let dim = photo(40, 30);
        let dim = crate::space::map_image(&dim, |q| crate::space::enc3(lin3(q).map(|v| v * 0.9)));
        assert_eq!(run(&p, &dim), dim);
        // One bright spot: it and its surroundings glow, the far corner does not.
        let mut img = flat(40, 40, [0.3, 0.3, 0.3]);
        img.data[20 * 40 + 20] = [1.0, 1.0, 1.0];
        let out = run(&p, &img);
        assert!(out.data[20 * 40 + 21][0] > img.data[0][0]);
        assert_eq!(out.data[0], img.data[0]);
    }
}
