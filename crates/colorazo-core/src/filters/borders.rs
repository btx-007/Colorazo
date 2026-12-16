//! Image Borders · `borders` (BUILD_PLAN §6.37, guide p.311): the shared border types of `azo-core`,
//! drawn in black or white. No blend menu.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::borders::Params;
use crate::space::ImageE;
use crate::stats::Stats;
use azo_core::filters::borders::{self, BorderParams};
use azo_core::filters::Target;
use azo_core::presets::borders::border_type;

pub const INFO: FilterInfo = FilterInfo {
    id: "borders",
    name: "Image Borders",
    name_key: "filter.borders",
    page: 311,
    blend_allowed: false,
    plugin_safe: true,
    needs_stats: false,
    looks: &[
        "Type 1", "Type 2", "Type 3", "Type 4", "Type 5", "Type 6", "Type 7", "Type 8", "Type 9",
        "Type 10", "Type 11", "Type 12", "Type 13", "Type 14", "Type 15",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    (n < INFO.looks.len()).then(|| Params {
        border_id: alloc::format!("type_{}", n + 1),
        ..Params::default()
    })
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    let Some((n, kind)) = border_type(&p.border_id) else {
        return img.clone();
    };
    let mut out = img.clone();
    let bp = BorderParams {
        kind: *kind,
        type_number: n as u32,
        size: p.size,
        spread: p.spread,
        style: p.style,
        seed: p.seed,
        colour: Some(p.colour.value()),
    };
    borders::apply(&mut Target::Rgb(&mut out), &bp, &ctx.canvas);
    out
}

pub fn measure(_img: &ImageE, _p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    None
}

/// Drawn from canvas positions: no margin needed.
pub fn reach_pct(_p: &Params) -> f32 {
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::settings::borders::BorderColour;

    #[test]
    fn off_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterParams::Borders(Params::default()), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Borders);
    }

    #[test]
    fn border_has_the_chosen_colour() {
        let img = flat(60, 40, [0.5, 0.4, 0.3]);
        for (colour, want) in [(BorderColour::Black, 0.0), (BorderColour::White, 1.0)] {
            let p = Params {
                colour,
                size: 60.0,
                style: 0.0,
                ..look(0).unwrap()
            };
            let out = run(&FilterParams::Borders(p), &img);
            assert_eq!(out.data[0], [want; 3], "{colour:?}");
            // The centre is untouched.
            assert_eq!(out.data[20 * 60 + 30], img.data[20 * 60 + 30]);
        }
    }
}
