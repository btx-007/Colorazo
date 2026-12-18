//! Cross Processing · `cross_process` (BUILD_PLAN §6.14, guide p.289).
//!
//! Three channel curves per method (`presets::cross`); `out = lerp(p, (cR(r), cG(g), cB(b)), t)`.

use super::FilterCtx;
use crate::presets::cross::curves;
use crate::registry::FilterInfo;
use crate::settings::cross_process::{Method, Params};
use crate::space::{fit, map_image, ImageE};
use crate::stats::Stats;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "cross_process",
    name: "Cross Processing",
    name_key: "filter.cross_process",
    page: 289,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["N1", "N2", "N3", "N4", "S1", "S2", "S3", "S4"],
};

pub fn look(n: usize) -> Option<Params> {
    Some(Params {
        method: *Method::ALL.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let t = p.strength / 100.0;
    if t == 0.0 {
        return img.clone();
    }
    let cv = curves(p.method);
    // Each channel's power as a table (see `PowP`); the same curve as `Curve::at`.
    let pw = cv.map(|c| crate::space::PowP::new(c.gamma));
    map_image(img, |px| {
        fit([0, 1, 2].map(|k| {
            let c = &cv[k];
            let y = c.lift + (c.gain - c.lift) * pw[k].at(px[k].clamp(0.0, 1.0));
            lerp(px[k], y, t)
        }))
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
        let p = Params {
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::CrossProcess(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::CrossProcess);
    }

    #[test]
    fn n1_lifts_blue_blacks() {
        let p = FilterParams::CrossProcess(Params {
            strength: 100.0,
            ..Params::default()
        });
        let q = run(&p, &flat(2, 2, [0.0, 0.0, 0.0])).data[0];
        assert!((q[2] - 0.08).abs() < 1e-6 && q[2] > q[0]);
    }
}
