//! The shared Film Look model (BUILD_PLAN §6.20–6.23), used by the four Film Look families and by Old Photo.
//!
//! Per channel `x^γ`, then `lift + (1 − lift)·x`; contrast (shared curve on L); saturation; split tint (soft
//! light, shadows `amount·wS`, highlights `amount·wH`); fade lifts blacks `x' = 0.25·fade + (1 − 0.25·fade)·x`;
//! grain = the shared grain engine with colour grain (independent noise on L, a, b; 30 % chroma); vignette = the
//! shared vignette (circle, size 70). `out = lerp(p, film(p), strength)`.

use super::vignette::vignette_image;
use super::{add_grain, contrast_l, on_l, split_tint, FilterCtx};
use crate::presets::films::Film;
use crate::settings::film_look::FilmDetails;
use crate::space::{fit, map_image, sat, ImageE, PowP};
use azo_core::filters::grain::{GrainLayer, FILM_SEED};
use azo_core::filters::vignette::VignetteParams;
use azo_core::math::lerp;

/// Grain amplitude (Oklab L) at grain 100 %.
pub const GRAIN_AMPLITUDE: f32 = 0.06;
/// Grain σ in full-resolution pixels at grain size 1.
pub const GRAIN_SIGMA: f32 = 0.7;
/// Share of the grain put on Oklab a and b.
pub const GRAIN_CHROMA: f32 = 0.3;
/// Size of the film vignette (the shared vignette's size slider).
pub const VIGNETTE_SIZE: f32 = 70.0;

/// Fade: lifts the blacks, `fade` 0..1.
#[inline]
pub fn fade(x: f32, fade: f32) -> f32 {
    0.25 * fade + (1.0 - 0.25 * fade) * x
}

/// The shared grain layer of the film model: `amount` 0..1, `size` 0.5..3.
pub fn grain_layer(amount: f32, size: f32, ctx: &FilterCtx) -> Option<GrainLayer> {
    (amount > 0.0).then_some(GrainLayer {
        sigma: GRAIN_SIGMA * size,
        amplitude: GRAIN_AMPLITUDE * amount,
        hardness: 0.4,
        clumping: 0.0,
        seed: FILM_SEED ^ ctx.seed,
    })
}

/// The shared vignette with a circle of size [`VIGNETTE_SIZE`]; `amount` −1..1.
pub fn film_vignette(img: &ImageE, amount: f32, ctx: &FilterCtx) -> ImageE {
    if amount == 0.0 {
        return img.clone();
    }
    let vp = VignetteParams {
        amount: amount.clamp(-1.0, 1.0),
        shape: 0.0,
        size: VIGNETTE_SIZE,
        center: [0.5, 0.5],
    };
    vignette_image(img, &vp, ctx)
}

/// The film itself (before the strength mix).
pub fn film(img: &ImageE, d: &FilmDetails, ctx: &FilterCtx) -> ImageE {
    let gamma = [d.gamma_r, d.gamma_g, d.gamma_b];
    let (ts, tf) = (d.saturation / 100.0, d.fade / 100.0);
    let (as_, ah) = (d.shadow_tint / 100.0, d.highlight_tint / 100.0);
    let pw = gamma.map(PowP::new);
    let mut cur = map_image(img, |px| {
        [0, 1, 2].map(|k| {
            let x = pw[k].at(px[k].clamp(0.0, 1.0));
            d.lift + (1.0 - d.lift) * x
        })
    });
    if d.contrast != 0.0 {
        cur = on_l(&cur, |l| contrast_l(l, d.contrast));
    }
    cur = map_image(&cur, |px| {
        let q = fit(sat(px, 1.0 + ts));
        let q = split_tint(q, d.shadow_hue, as_, d.highlight_hue, ah);
        if tf > 0.0 {
            q.map(|x| fade(x, tf))
        } else {
            q
        }
    });
    if let Some(layer) = grain_layer(d.grain / 100.0, d.grain_size, ctx) {
        cur = add_grain(&cur, &layer, GRAIN_CHROMA, ctx);
    }
    film_vignette(&cur, d.vignette / 100.0, ctx)
}

/// `lerp(p, film(p), strength)`, strength 0..1.
pub fn apply_film(img: &ImageE, d: &FilmDetails, strength: f32, ctx: &FilterCtx) -> ImageE {
    if strength == 0.0 {
        return img.clone();
    }
    let mut out = film(img, d, ctx);
    if strength < 1.0 {
        for (q, o) in out.data.iter_mut().zip(&img.data) {
            *q = fit([0, 1, 2].map(|k| lerp(o[k], q[k], strength)));
        }
    }
    out
}

/// Look names of a family (its film names).
pub fn names(family: &'static [Film]) -> impl Iterator<Item = &'static str> {
    family.iter().map(|f| f.name)
}

/// Defines a Film Look family filter module: `INFO`, `look`, `apply`, `measure`, `reach_pct` and tests.
macro_rules! film_filter {
    ($id:literal, $name:literal, $page:literal, $table:expr, $settings:ident, $kind:ident, [$($look:literal),* $(,)?]) => {
        use super::film_look::apply_film;
        use super::FilterCtx;
        use crate::registry::FilterInfo;
        use crate::settings::$settings::Params;
        use crate::space::ImageE;
        use crate::stats::Stats;

        pub const INFO: FilterInfo = FilterInfo {
            id: $id,
            name: $name,
            name_key: concat!("filter.", $id),
            page: $page,
            blend_allowed: true,
            plugin_safe: true,
            needs_stats: false,
            looks: &[$($look),*],
        };

        pub fn look(n: usize) -> Option<Params> {
            $table.get(n).map(Params::of)
        }

        pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
            apply_film(img, &p.details, p.strength / 100.0, ctx)
        }

        pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
            None
        }

        /// The grain makes its own margin; the vignette is positional.
        pub fn reach_pct(_p: &Params) -> f32 {
            0.0
        }

        #[cfg(test)]
        mod tests {
            use super::*;
            use crate::filters::testing::*;
            use crate::registry::{FilterKind, FilterParams};

            #[test]
            fn zero_strength_is_identity() {
                let img = photo(40, 30);
                let p = Params {
                    strength: 0.0,
                    ..Params::default()
                };
                assert_eq!(run(&FilterParams::$kind(p), &img), img);
            }

            #[test]
            fn looks_stay_in_range() {
                check_looks_on_extremes(FilterKind::$kind);
            }

            #[test]
            fn look_names_are_the_films() {
                let names: alloc::vec::Vec<_> = super::super::film_look::names($table).collect();
                assert_eq!(INFO.looks, names.as_slice());
            }

            #[test]
            fn grain_is_deterministic() {
                let img = photo(40, 30);
                let p = FilterKind::$kind.look(0).unwrap();
                assert_eq!(run(&p, &img), run(&p, &img));
            }
        }
    };
}
pub(crate) use film_filter;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;

    #[test]
    fn a_neutral_film_changes_nothing_but_rounding() {
        let img = photo(40, 30);
        let out = film(&img, &FilmDetails::default(), &FilterCtx::whole(40, 30));
        assert!(max_diff(&out, &img) < 1e-5);
    }
}
