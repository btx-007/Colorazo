//! Smart Contrast · `smart_contrast` (BUILD_PLAN §6.51, guide p.319). Needs whole-image statistics, so it is
//! not plug-in safe.
//!
//! Stats (measured on the proxy and reused at full size and in tiles): the mean Oklab a, b of the neutral-ish
//! midtones (0.2 < L < 0.8, C < 0.1) and the 0.5 % / 99.5 % percentiles of L.
//! Algorithm: `a −= tc·ā`, `b −= tc·b̄` (cast removal); levels from the percentiles to 0..1, mixed by `tco`;
//! dynamic = the Detail Boost detail with r = 3 %, amount `td`.

use super::{compose, detail, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::smart_contrast::Params;
use crate::space::{split_oklab, ImageE};
use crate::stats::Stats;
use alloc::vec::Vec;
use azo_core::math::lerp;

pub const INFO: FilterInfo = FilterInfo {
    id: "smart_contrast",
    name: "Smart Contrast",
    name_key: "filter.smart_contrast",
    page: 319,
    blend_allowed: true,
    plugin_safe: false,
    needs_stats: true,
    looks: &["Auto", "Contrast Only", "Detail"],
};

/// Radius of the dynamic contrast, % of the short side.
pub const DYNAMIC_RADIUS_PCT: f32 = 3.0;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => Params {
            cast: 30.0,
            contrast: 40.0,
            dynamic: 30.0,
        },
        1 => Params {
            contrast: 50.0,
            ..d
        },
        2 => Params { dynamic: 60.0, ..d },
        _ => return None,
    })
}

/// `[ā, b̄, L 0.5 %, L 99.5 %]` of an image.
pub fn image_stats(img: &ImageE) -> Stats {
    let (l, ab) = split_oklab(img);
    let (mut sa, mut sb, mut n) = (0.0f64, 0.0f64, 0usize);
    for (lv, [a, b]) in l.data.iter().zip(&ab) {
        if *lv > 0.2 && *lv < 0.8 && libm::sqrtf(a * a + b * b) < 0.1 {
            sa += *a as f64;
            sb += *b as f64;
            n += 1;
        }
    }
    let (ma, mb) = if n > 0 {
        ((sa / n as f64) as f32, (sb / n as f64) as f32)
    } else {
        (0.0, 0.0)
    };
    let mut sorted: Vec<f32> = l.data.clone();
    let pick = |v: &mut Vec<f32>, q: f32| -> f32 {
        if v.is_empty() {
            return 0.0;
        }
        let k = ((v.len() - 1) as f32 * q) as usize;
        *v.select_nth_unstable_by(k, f32::total_cmp).1
    };
    let lo = pick(&mut sorted, 0.005);
    let hi = pick(&mut sorted, 0.995);
    Stats {
        values: alloc::vec![ma, mb, lo, hi],
    }
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, stats: Option<&Stats>) -> ImageE {
    let (tc, tco, td) = (p.cast / 100.0, p.contrast / 100.0, p.dynamic / 100.0);
    if tc == 0.0 && tco == 0.0 && td == 0.0 {
        return img.clone();
    }
    // Without measurements (the plug-in, or only Dynamic is used) measure this image when needed.
    let own = match stats {
        Some(s) if s.values.len() == 4 => None,
        _ if tc > 0.0 || tco > 0.0 => Some(image_stats(img)),
        _ => None,
    };
    let st = own.as_ref().or(stats);
    let [ma, mb, lo, hi] = [0, 1, 2, 3].map(|i| st.and_then(|s| s.get(i)).unwrap_or(0.0));
    let (mut l, mut ab) = split_oklab(img);
    if tc > 0.0 {
        for v in &mut ab {
            v[0] -= tc * ma;
            v[1] -= tc * mb;
        }
    }
    if tco > 0.0 && hi - lo > 0.01 {
        for v in &mut l.data {
            *v = lerp(*v, ((*v - lo) / (hi - lo)).clamp(0.0, 1.0), tco);
        }
    }
    detail(&mut l, td, DYNAMIC_RADIUS_PCT, ctx.radii);
    compose(img, &l, &ab)
}

pub fn measure(img: &ImageE, p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    (p.cast > 0.0 || p.contrast > 0.0).then(|| image_stats(img))
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.dynamic > 0.0 {
        2.0 * DYNAMIC_RADIUS_PCT
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::render::{render, render_region, render_via_proxy, RenderCtx};
    use crate::space::oklab;
    use crate::stack::Settings;

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        assert_eq!(
            run(&FilterParams::SmartContrast(Params::default()), &img),
            img
        );
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::SmartContrast);
    }

    #[test]
    fn removes_a_cast_and_stretches() {
        // A flat, bluish image.
        let mut img = photo(60, 40);
        for px in &mut img.data {
            *px = [px[0] * 0.5 + 0.2, px[1] * 0.5 + 0.2, px[2] * 0.5 + 0.3];
        }
        let p = FilterParams::SmartContrast(Params {
            cast: 100.0,
            contrast: 100.0,
            dynamic: 0.0,
        });
        let out = run(&p, &img);
        let mean_b = |im: &ImageE| im.data.iter().map(|q| oklab(*q)[2]).sum::<f32>();
        assert!(mean_b(&out).abs() < mean_b(&img).abs());
        let range = |im: &ImageE| {
            let ls: Vec<f32> = im.data.iter().map(|q| oklab(*q)[0]).collect();
            ls.iter().cloned().fold(0.0, f32::max) - ls.iter().cloned().fold(1.0, f32::min)
        };
        assert!(range(&out) > range(&img));
    }

    /// BUILD_PLAN §12 phase 2: the same result at proxy and full resolution (the stats are reused), and tiles
    /// of the full render match it.
    #[test]
    fn proxy_and_full_resolution_agree() {
        let img = photo(160, 120);
        let mut s = Settings::default();
        s.add(FilterKind::SmartContrast).unwrap();
        let mut ctx = RenderCtx::proxy(80, 160);
        let proxy_out = render(&img.downscale_to(80), &s, &mut ctx);
        assert_eq!(ctx.stats.len(), 1);
        let full = render_via_proxy(&img, &s, 80);
        // The full render, downscaled, looks like the proxy render.
        assert!(max_diff(&full.downscale_to(80), &proxy_out) < 0.06);
        // Full render with the proxy's stats == render_via_proxy, and tiles match it.
        let full2 = render(&img, &s, &mut ctx.for_full_res());
        assert_eq!(full, full2);
        let r = azo_core::image::Region {
            x: 40,
            y: 30,
            w: 60,
            h: 50,
        };
        let part = render_region(&img, &s, &ctx, r);
        assert!(max_diff(&part, &crate::render::crop(&full, r)) < 1.0 / 255.0);
        // Measuring on the full image instead gives nearly the same stats.
        let own = image_stats(&img);
        let used = ctx
            .stats
            .get(crate::stats::prefix_keys(&s.stack)[0])
            .unwrap();
        for i in 0..4 {
            assert!((own.values[i] - used.values[i]).abs() < 0.03, "{i}");
        }
    }
}
