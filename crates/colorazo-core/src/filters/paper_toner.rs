//! Paper Toner · `paper_toner` (BUILD_PLAN §6.46, guide p.316).
//!
//! Converts to B&W (`Y` of the linear pixel, encoded; a grey input stays as it is), then the shared toning
//! engine of `azo-core` with one of the shared tonings; `out = lerp(p, toned, tst)`.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::paper_toner::Params;
use crate::space::{enc, enc3, fit, lin3, luma, ImageE};
use crate::stats::Stats;
use alloc::string::ToString;
use azo_core::filters::toning::{self, ToningParams};
use azo_core::image::GrayF32;
use azo_core::math::lerp;
use azo_core::presets::tonings::{toning_by_name, TONINGS};

/// The shared tonings without "Neutral", in the shared order (look n = `TONINGS[n + 1]`).
pub const LOOKS: [&str; 17] = [
    "Sepia 1",
    "Sepia 2",
    "Warm Paper",
    "Selenium 1",
    "Selenium 2",
    "Cyanotype",
    "Gold",
    "Copper",
    "Platinum",
    "Coffee",
    "Split Cool/Warm",
    "Split Warm/Cool",
    "Antique",
    "Tea",
    "Blue Steel",
    "Rose",
    "Olive",
];

pub const INFO: FilterInfo = FilterInfo {
    id: "paper_toner",
    name: "Paper Toner",
    name_key: "filter.paper_toner",
    page: 316,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &LOOKS,
};

pub fn look(n: usize) -> Option<Params> {
    let t = TONINGS.get(n + 1)?;
    Some(Params {
        toner: t.id.to_string(),
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let tst = p.strength / 100.0;
    let Some(t) = toning_by_name(&p.toner) else {
        return img.clone();
    };
    if tst == 0.0 {
        return img.clone();
    }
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
    let mut toned = toning::apply(&gray, &tp);
    for (q, o) in toned.data.iter_mut().zip(&img.data) {
        let e = enc3(*q);
        *q = fit([0, 1, 2].map(|k| lerp(o[k], e[k], tst)));
    }
    toned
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
        assert_eq!(run(&FilterParams::PaperToner(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::PaperToner);
    }

    #[test]
    fn look_names_match_the_shared_tonings() {
        assert_eq!(LOOKS.len() + 1, TONINGS.len());
        for (n, name) in LOOKS.iter().enumerate() {
            assert_eq!(*name, TONINGS[n + 1].name);
        }
    }

    #[test]
    fn sepia_is_warm() {
        let p = FilterParams::PaperToner(Params {
            strength: 100.0,
            ..Params::default()
        });
        let q = run(&p, &flat(2, 2, [0.45, 0.45, 0.45])).data[0];
        assert!(q[0] > q[2], "{q:?}");
    }
}
