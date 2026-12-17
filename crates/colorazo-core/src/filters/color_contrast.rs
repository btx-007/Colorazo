//! Color Contrast · `color_contrast` (BUILD_PLAN §6.11, guide p.287).
//!
//! `d = cos(h_p − h)·s_p` (HSV hue and saturation: +1 at the chosen hue, −1 at its opposite);
//! `L' = L + 0.25·tc·d·(1 − |2L − 1|)` on Oklab L (hue and chroma kept); then saturation and brightness.

use super::{brighten, saturate, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::color_contrast::Params;
use crate::space::{fit, hsv, map_image, oklab, set_l, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "color_contrast",
    name: "Color Contrast",
    name_key: "filter.color_contrast",
    page: 287,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Orange/Blue", "Red/Cyan", "Green/Magenta", "Yellow/Violet"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    let hue = [30.0, 0.0, 120.0, 60.0];
    Some(Params {
        hue: *hue.get(n)?,
        ..d
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tc = p.contrast / 100.0;
    let cur = if tc == 0.0 {
        img.clone()
    } else {
        map_image(img, |px| {
            let (h, s, _) = hsv(px);
            let d = libm::cosf((h - p.hue).to_radians()) * s;
            if d == 0.0 {
                return px;
            }
            let l = oklab(px)[0];
            let l2 = l + 0.25 * tc * d * (1.0 - (2.0 * l - 1.0).abs());
            fit(set_l(px, l2.clamp(0.0, 1.0)))
        })
    };
    brighten(saturate(cur, p.saturation), p.brightness)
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
            contrast: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::ColorContrast(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::ColorContrast);
    }

    #[test]
    fn lightens_the_hue_and_darkens_its_opposite() {
        let p = FilterKind::ColorContrast.look(0).unwrap();
        let orange = flat(2, 2, [0.7, 0.45, 0.25]);
        let blue = flat(2, 2, [0.25, 0.4, 0.7]);
        let l = |im: &ImageE| oklab(im.data[0])[0];
        assert!(l(&run(&p, &orange)) > l(&orange));
        assert!(l(&run(&p, &blue)) < l(&blue));
    }
}
