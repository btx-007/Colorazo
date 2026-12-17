//! Reflector · `reflector` (BUILD_PLAN §6.52, guide p.319).
//!
//! In linear light. `d` = distance from the source along the light direction (units of the short side S; behind
//! the source, the plain distance); `m = 1 − smooth(0, 0.2 + 0.8·tf, d)`; shadow weight `wS(L)^0.5`;
//! `out = p + 0.5·ts·m·wS^0.5·c·(1 − p)` with the light's colour `c`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::reflector::{Light, Params};
use crate::space::{enc3, fit, lin3, map_indexed, oklab, w_s, ImageE};
use crate::stats::Stats;
use azo_core::math::smooth;

pub const INFO: FilterInfo = FilterInfo {
    id: "reflector",
    name: "Reflector",
    name_key: "filter.reflector",
    page: 319,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    // Soft Gold first: it is the default light.
    looks: &["Soft Gold", "Gold", "Silver"],
};

pub fn look(n: usize) -> Option<Params> {
    let l = [Light::SoftGold, Light::Gold, Light::Silver];
    Some(Params {
        light: *l.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let ts = p.strength / 100.0;
    if ts == 0.0 {
        return img.clone();
    }
    let c = p.light.colour();
    let cv = &ctx.canvas;
    let s = cv.short().max(1.0);
    let (sx, sy) = (p.source[0] * cv.w, p.source[1] * cv.h);
    let a = p.angle.to_radians();
    let (dx, dy) = (libm::cosf(a), libm::sinf(a));
    let reach = 0.2 + 0.8 * p.falloff / 100.0;
    let w = img.w as usize;
    let mut out = img.clone();
    map_indexed(&mut out, |i, px| {
        let (x, y) = (cv.x(i % w) - sx, cv.y(i / w) - sy);
        let along = (x * dx + y * dy) / s;
        let d = if along >= 0.0 {
            along
        } else {
            libm::sqrtf(x * x + y * y) / s
        };
        let m = 1.0 - smooth(0.0, reach, d);
        if m == 0.0 {
            return px;
        }
        let k = 0.5 * ts * m * libm::sqrtf(w_s(oklab(px)[0]));
        if k == 0.0 {
            return px;
        }
        let l = lin3(px);
        fit(enc3([0, 1, 2].map(|j| l[j] + k * c[j] * (1.0 - l[j]))))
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

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        let p = Params {
            strength: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Reflector(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Reflector);
    }

    #[test]
    fn lights_shadows_near_the_source() {
        let img = flat(60, 40, [0.2, 0.2, 0.2]);
        let out = run(&FilterKind::Reflector.look(1).unwrap(), &img);
        let near = out.data[20 * 60 + 12];
        let far = out.data[20 * 60 + 59];
        assert!(near[0] > far[0] && near[0] > near[2], "{near:?} {far:?}");
    }
}
