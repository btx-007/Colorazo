//! Graduated Fog · `grad_fog` (BUILD_PLAN §6.31, guide p.300): the Fog result (§6.26, default brightness and
//! no tint) mixed by the gradient `G`, `out = lerp(p, fog, tf·G)` in linear light.

use super::fog::{blur_pct, fogged, mix_fog};
use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::fog::Params as FogParams;
use crate::settings::grad_fog::Params;
use crate::space::ImageE;
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "grad_fog",
    name: "Graduated Fog",
    name_key: "filter.grad_fog",
    page: 300,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Upper Fog", "Ground Fog", "Light"],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => {
            let mut p = d;
            p.gradient.rotation = 180.0;
            p
        }
        2 => Params { fog: 25.0, ..d },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tf = p.fog / 100.0;
    if tf == 0.0 {
        return img.clone();
    }
    let fp = FogParams {
        fog: p.fog,
        blur: p.blur,
        ..FogParams::default()
    };
    let fog = fogged(img, &fp, ctx);
    let g = p.gradient.gradient(&ctx.canvas);
    let w = img.w as usize;
    mix_fog(img, &fog, |i| tf * g.at(i % w, i / w))
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

pub fn reach_pct(p: &Params) -> f32 {
    if p.fog > 0.0 {
        2.0 * blur_pct(p.blur / 100.0)
    } else {
        0.0
    }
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
            fog: 0.0,
            ..Params::default()
        };
        assert_eq!(run(&FilterParams::GradFog(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::GradFog);
    }

    #[test]
    fn fog_is_on_top_only() {
        let img = photo(40, 60);
        let out = run(&FilterKind::GradFog.look(0).unwrap(), &img);
        let row_diff = |y: usize| {
            (0..40)
                .map(|x| (out.data[y * 40 + x][1] - img.data[y * 40 + x][1]).abs())
                .sum::<f32>()
        };
        assert!(row_diff(3) > 0.1);
        assert!(row_diff(57) < 1e-4);
    }
}
