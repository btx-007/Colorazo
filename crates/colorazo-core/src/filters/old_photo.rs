//! Old Photo · `old_photo` (BUILD_PLAN §6.45, guide p.316).
//!
//! Sepia / Silver / Salt Print: the shared toning on the luminance (tonings `sepia1`, `platinum`, `antique`).
//! Early / Faded / Yellowed Color: the Film Look model with Early 1, Faded 1 and Early 3 Warm Print (their own
//! fade, grain and vignette left out: this filter has its own). Then fade, shared grain and shared vignette
//! (amount `−tv`); `out = lerp(p, result, tst)`.

use super::film_look::{apply_film, fade, film_vignette, grain_layer};
use super::{add_grain, FilterCtx};
use crate::presets::films::{find, EARLY, FADED};
use crate::registry::FilterInfo;
use crate::settings::film_look::FilmDetails;
use crate::settings::old_photo::{Params, Style};
use crate::space::{enc, enc3, fit, lin3, luma, map_image, ImageE};
use crate::stats::Stats;
use azo_core::filters::toning::{self, ToningParams};
use azo_core::image::GrayF32;
use azo_core::math::lerp;
use azo_core::presets::tonings::toning_by_name;

pub const INFO: FilterInfo = FilterInfo {
    id: "old_photo",
    name: "Old Photo",
    name_key: "filter.old_photo",
    page: 316,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Sepia Print",
        "Silver Print",
        "Salt Print",
        "Early Color",
        "Faded Color",
        "Yellowed Color",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    Some(Params {
        style: *Style::ALL.get(n)?,
        ..Params::default()
    })
}

/// Toned luminance with one of the shared tonings.
fn toned(img: &ImageE, id: &str) -> ImageE {
    let t = toning_by_name(id).expect("shared toning");
    let gray = GrayF32 {
        w: img.w,
        h: img.h,
        data: img
            .data
            .iter()
            .map(|q| enc(luma(lin3(*q)).clamp(0.0, 1.0)))
            .collect(),
    };
    let tp = ToningParams {
        strength: t.strength / 100.0,
        silver_hue: t.silver_hue,
        silver_toning: t.silver_toning / 100.0,
        paper_hue: t.paper_hue,
        paper_toning: t.paper_toning / 100.0,
        balance: t.balance,
    };
    map_image(&toning::apply(&gray, &tp), |q| fit(enc3(q)))
}

/// The base look of a style.
fn base(img: &ImageE, style: Style, ctx: &FilterCtx) -> ImageE {
    let film = |family, name| {
        let mut d = FilmDetails::of(find(family, name).expect("film"));
        d.fade = 0.0;
        d.grain = 0.0;
        d.vignette = 0.0;
        apply_film(img, &d, 1.0, ctx)
    };
    match style {
        Style::SepiaPrint => toned(img, "sepia1"),
        Style::SilverPrint => toned(img, "platinum"),
        Style::SaltPrint => toned(img, "antique"),
        Style::EarlyColor => film(EARLY, "Early 1"),
        Style::FadedColor => film(FADED, "Faded 1"),
        Style::YellowedColor => film(EARLY, "Early 3 Warm Print"),
    }
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    if tst == 0.0 {
        return img.clone();
    }
    let mut r = base(img, p.style, ctx);
    let tf = p.fade / 100.0;
    if tf > 0.0 {
        r = map_image(&r, |q| q.map(|x| fade(x, tf)));
    }
    if let Some(layer) = grain_layer(p.grain / 100.0, 1.0, ctx) {
        r = add_grain(&r, &layer, 0.0, ctx);
    }
    r = film_vignette(&r, -p.vignette / 100.0, ctx);
    if tst < 1.0 {
        for (q, o) in r.data.iter_mut().zip(&img.data) {
            *q = fit([0, 1, 2].map(|k| lerp(o[k], q[k], tst)));
        }
    }
    r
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
        assert_eq!(run(&FilterParams::OldPhoto(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::OldPhoto);
    }

    #[test]
    fn sepia_is_warm_and_faded() {
        let p = FilterParams::OldPhoto(Params {
            strength: 100.0,
            grain: 0.0,
            vignette: 0.0,
            ..Params::default()
        });
        let q = run(&p, &flat(4, 4, [0.0, 0.0, 0.0])).data[0];
        assert!(q[0] > 0.05, "blacks are lifted: {q:?}");
        let q = run(&p, &flat(4, 4, [0.4, 0.5, 0.6])).data[0];
        assert!(q[0] > q[2], "{q:?}");
    }
}
