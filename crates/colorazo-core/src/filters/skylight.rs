//! Skylight · `skylight` (BUILD_PLAN §6.55, guide p.322).
//!
//! In linear light: `p·lerp(1, (1.04, 1.00, 0.88), t)`; a dominant blue is reduced,
//! `b −= 0.15·t·max(0, b − max(r, g))`; the luminance is restored.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::skylight::Params;
use crate::space::{enc3, fit, lin3, luma, map_image, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "skylight",
    name: "Skylight",
    name_key: "filter.skylight",
    page: 322,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Strong"],
};

pub const GAINS: [f32; 3] = [1.04, 1.00, 0.88];

pub fn look(n: usize) -> Option<Params> {
    Some(match n {
        0 => Params::default(),
        1 => Params { strength: 60.0 },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let t = p.strength / 100.0;
    if t == 0.0 {
        return img.clone();
    }
    let g = GAINS.map(|v| lerp(1.0, v, t));
    map_image(img, |px| {
        let l = lin3(px);
        let y0 = luma(l);
        let mut q = [l[0] * g[0], l[1] * g[1], l[2] * g[2]];
        q[2] -= 0.15 * t * (q[2] - q[0].max(q[1])).max(0.0);
        let y1 = luma(q);
        let k = if y1 > 1e-9 { y0 / y1 } else { 1.0 };
        fit(enc3(q.map(|v| v * k)))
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
    fn zero_is_identity() {
        let img = photo(40, 30);
        assert_eq!(
            run(&FilterParams::Skylight(Params { strength: 0.0 }), &img),
            img
        );
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Skylight);
    }

    #[test]
    fn warms_and_keeps_luminance() {
        let img = photo(40, 30);
        let out = run(&FilterKind::Skylight.look(1).unwrap(), &img);
        assert!(mean(&out, 2) < mean(&img, 2));
        let y = |im: &ImageE| im.data.iter().map(|q| luma(lin3(*q))).sum::<f32>();
        assert!((y(&out) - y(&img)).abs() / y(&img) < 0.01);
    }
}
