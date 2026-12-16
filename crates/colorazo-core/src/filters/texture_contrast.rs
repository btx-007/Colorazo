//! Texture Contrast · `texture_contrast` (BUILD_PLAN §6.58, guide p.324).
//!
//! On Oklab L: `det = L − blur(L, σ)`; `L' = L + 2·gain·(th·wH + tm·wM + ts·wS)·det`; then saturation.
//! σ and gain by type: Standard 1.5 % ×1, Strong 1.5 % ×2, Fine 0.5 % ×1, Soft 3 % ×0.6.

use super::{on_l, saturate, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::texture_contrast::{Kind, Params};
use crate::space::{w_h, w_m, w_s, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "texture_contrast",
    name: "Texture Contrast",
    name_key: "filter.texture_contrast",
    page: 324,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Strong", "Fine", "Soft"],
};

pub fn look(n: usize) -> Option<Params> {
    let kind = [Kind::Standard, Kind::Strong, Kind::Fine, Kind::Soft].get(n)?;
    Some(Params {
        kind: *kind,
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let (th, tm, ts) = (p.highlights / 100.0, p.midtones / 100.0, p.shadows / 100.0);
    let cur = if th == 0.0 && tm == 0.0 && ts == 0.0 {
        img.clone()
    } else {
        let (sigma, gain) = p.kind.sigma_gain();
        on_l(img, |l| {
            let blur = azo_core::blur::gaussian_blur(l, ctx.radii.px(sigma, l));
            azo_core::par::for_each_chunk_mut(&mut l.data, |start, chunk| {
                for (j, v) in chunk.iter_mut().enumerate() {
                    let s = th * w_h(*v) + tm * w_m(*v) + ts * w_s(*v);
                    *v = (*v + 2.0 * gain * s * (*v - blur.data[start + j])).clamp(0.0, 1.0);
                }
            });
        })
    };
    saturate(cur, p.saturation)
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    2.0 * p.kind.sigma_gain().0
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
            highlights: 0.0,
            midtones: 0.0,
            shadows: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::TextureContrast(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::TextureContrast);
    }

    #[test]
    fn strong_does_more_than_standard() {
        let img = photo(60, 40);
        let a = max_diff(
            &run(&FilterKind::TextureContrast.look(0).unwrap(), &img),
            &img,
        );
        let b = max_diff(
            &run(&FilterKind::TextureContrast.look(1).unwrap(), &img),
            &img,
        );
        assert!(b > a && a > 0.0);
    }
}
