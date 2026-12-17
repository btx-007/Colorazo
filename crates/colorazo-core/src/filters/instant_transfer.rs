//! Instant Transfer · `instant_transfer` (BUILD_PLAN §6.50, guide p.318). No blend menu.
//!
//! Fade lift; saturation; contrast; split tint, shadows cyan (190°) and highlights warm (40°) at `0.3·tcs`;
//! mottling: `± 0.05·tt` of smooth value noise (3 % of the short side) on Oklab L; border = the shared Image
//! Borders type 7, size 25 (when `border`).

use super::film_look::fade;
use super::{contrast_l, on_l, saturate, split_tint, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::instant_transfer::Params;
use crate::space::{map_image, ImageE};
use crate::stats::Stats;
use azo_core::filters::borders::{self, BorderParams};
use azo_core::filters::Target;
use azo_core::noise::value_noise;
use azo_core::presets::borders::border_type;

pub const INFO: FilterInfo = FilterInfo {
    id: "instant_transfer",
    name: "Instant Transfer",
    name_key: "filter.instant_transfer",
    page: 318,
    blend_allowed: false,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Standard", "Washed", "No Border"],
};

/// Mottling cell size, % of the short side.
pub const MOTTLE_PCT: f32 = 3.0;
/// The shared border type and its size.
pub const BORDER_ID: &str = "type_7";
pub const BORDER_SIZE: f32 = 25.0;
const MOTTLE_SEED: u32 = 0x1A57_7A1E;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            fade: 60.0,
            saturation: -60.0,
            ..d
        },
        2 => Params { border: false, ..d },
        _ => return None,
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tf = p.fade / 100.0;
    let mut q = if tf > 0.0 {
        map_image(img, |px| px.map(|x| fade(x, tf)))
    } else {
        img.clone()
    };
    q = saturate(q, p.saturation);
    let tt = p.texture / 100.0;
    let cv = ctx.canvas;
    let cell = (MOTTLE_PCT / 100.0 * cv.short()).max(1.0);
    let w = img.w as usize;
    if p.contrast != 0.0 || tt > 0.0 {
        q = on_l(&q, |l| {
            contrast_l(l, p.contrast);
            if tt > 0.0 {
                for (i, v) in l.data.iter_mut().enumerate() {
                    let n = value_noise(
                        cv.x(i % w) / cell,
                        cv.y(i / w) / cell,
                        MOTTLE_SEED ^ ctx.seed,
                    );
                    *v = (*v + 0.05 * tt * (2.0 * n - 1.0)).clamp(0.0, 1.0);
                }
            }
        });
    }
    let a = 0.3 * p.color_shift / 100.0;
    if a > 0.0 {
        q = map_image(&q, |px| split_tint(px, 190.0, a, 40.0, a));
    }
    if p.border {
        if let Some((n, kind)) = border_type(BORDER_ID) {
            let bp = BorderParams {
                kind: *kind,
                type_number: n as u32,
                size: BORDER_SIZE,
                spread: 0.0,
                style: 50.0,
                seed: ctx.seed,
                colour: None,
            };
            borders::apply(&mut Target::Rgb(&mut q), &bp, &ctx.canvas);
        }
    }
    q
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
            color_shift: 0.0,
            fade: 0.0,
            saturation: 0.0,
            contrast: 0.0,
            texture: 0.0,
            border: false,
        };
        assert_eq!(run(&FilterParams::InstantTransfer(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::InstantTransfer);
    }

    #[test]
    fn border_is_drawn_only_when_on() {
        let img = flat(80, 60, [0.6, 0.6, 0.6]);
        let with = run(&FilterKind::InstantTransfer.look(0).unwrap(), &img);
        let without = run(&FilterKind::InstantTransfer.look(2).unwrap(), &img);
        assert!(with.data[0][0] < 0.2, "{:?}", with.data[0]);
        assert!(without.data[0][0] > 0.4);
    }
}
