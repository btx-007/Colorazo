//! Foliage · `foliage` (BUILD_PLAN §6.27, guide p.296).
//!
//! `w = F(p)·tf` (the foliage mask). Enhance: `sat(1 + 0.8w)`, `L + 0.05w`; Deepen: `sat(1 + 0.5w)`, `L − 0.10w`;
//! Golden: HSV hue moved toward 70° by up to `30°·w`. Leaf colours turn the hue by `(tl − 0.5)·20°·w` (above 50
//! toward yellow-green, below toward blue-green).

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::foliage::{Method, Params};
use crate::space::{
    fit, foliage, hsv, hue_diff, map_image, oklab, sat, set_l, with_hsv_hue, ImageE,
};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "foliage",
    name: "Foliage",
    name_key: "filter.foliage",
    page: 296,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Enhance", "Deepen", "Golden"],
};

/// Hue the Golden method moves leaves toward.
pub const GOLDEN_HUE: f32 = 70.0;

pub fn look(n: usize) -> Option<Params> {
    let m = [Method::Enhance, Method::Deepen, Method::Golden];
    Some(Params {
        method: *m.get(n)?,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (tf, tl) = (p.foliage / 100.0, p.leaf_colors / 100.0);
    if tf == 0.0 {
        return img.clone();
    }
    map_image(img, |px| {
        let w = foliage(px) * tf;
        if w == 0.0 {
            return px;
        }
        let mut q = px;
        match p.method {
            Method::Enhance => {
                q = fit(sat(q, 1.0 + 0.8 * w));
                q = set_l(q, (oklab(q)[0] + 0.05 * w).clamp(0.0, 1.0));
            }
            Method::Deepen => {
                q = fit(sat(q, 1.0 + 0.5 * w));
                q = set_l(q, (oklab(q)[0] - 0.10 * w).clamp(0.0, 1.0));
            }
            Method::Golden => {
                let h = hsv(q).0;
                let d = hue_diff(GOLDEN_HUE, h);
                let step = d.clamp(-30.0 * w, 30.0 * w);
                q = with_hsv_hue(q, h + step);
            }
        }
        // Yellow-green is a lower HSV hue than the foliage centre, blue-green a higher one.
        let turn = -(tl - 0.5) * 20.0 * w;
        if turn != 0.0 {
            q = with_hsv_hue(q, hsv(q).0 + turn);
        }
        fit(q)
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
            foliage: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::Foliage(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Foliage);
    }

    #[test]
    fn greens_change_and_reds_do_not() {
        let green = flat(2, 2, [0.3, 0.55, 0.2]);
        let red = flat(2, 2, [0.7, 0.2, 0.2]);
        let p = FilterKind::Foliage.look(0).unwrap();
        assert!(hsv(run(&p, &green).data[0]).1 > hsv(green.data[0]).1);
        assert_eq!(run(&p, &red), red);
        let golden = FilterKind::Foliage.look(2).unwrap();
        assert!(hsv(run(&golden, &green).data[0]).0 < hsv(green.data[0]).0);
    }
}
