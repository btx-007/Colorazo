//! Levels & Curves · `curves` (BUILD_PLAN §6.41, guide p.313, pp. 129–130).
//!
//! Per channel, on the encoded values: levels, then the master (RGB) curve, then that channel's own curve.
//! The maths are the shared `azo-core` levels and monotone curves. Identity parts are skipped, so the
//! neutral filter leaves the image bit-identical.

use super::FilterCtx;
use crate::registry::FilterInfo;
use crate::settings::curves::Params;
use crate::space::{channel, ImageE};
use crate::stats::Stats;
use alloc::vec;
use azo_core::filters::curves::{apply_curve, apply_levels};

pub const INFO: FilterInfo = FilterInfo {
    id: "curves",
    name: "Levels & Curves",
    name_key: "filter.curves",
    page: 313,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: false,
    looks: &["Linear", "Gentle S", "Strong S", "Matte", "Warm"],
};

pub fn look(n: usize) -> Option<Params> {
    let mut p = Params::default();
    let c = &mut p.curves;
    match n {
        0 => {}
        1 => c.rgb = vec![[0.0, 0.0], [0.25, 0.21], [0.75, 0.79], [1.0, 1.0]],
        2 => c.rgb = vec![[0.0, 0.0], [0.25, 0.16], [0.75, 0.84], [1.0, 1.0]],
        // Black lifted to 0.08.
        3 => c.rgb = vec![[0.0, 0.08], [0.5, 0.52], [1.0, 1.0]],
        // Red up, blue down at the midtones.
        4 => {
            c.red = vec![[0.0, 0.0], [0.5, 0.54], [1.0, 1.0]];
            c.blue = vec![[0.0, 0.0], [0.5, 0.45], [1.0, 1.0]];
        }
        _ => return None,
    }
    Some(p)
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, _stats: Option<&Stats>) -> ImageE {
    if p.is_identity() {
        return img.clone();
    }
    let own = [&p.curves.red, &p.curves.green, &p.curves.blue];
    let mut out = img.clone();
    for (c, curve) in own.iter().enumerate() {
        let mut g = channel(img, c);
        apply_levels(&mut g, &p.levels);
        apply_curve(&mut g, &p.curves.rgb);
        apply_curve(&mut g, curve);
        for (px, v) in out.data.iter_mut().zip(&g.data) {
            px[c] = *v;
        }
    }
    out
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
    fn neutral_is_identity() {
        let img = photo(40, 30);
        assert_eq!(run(&FilterParams::Curves(Params::default()), &img), img);
        assert_eq!(run(&FilterKind::Curves.look(0).unwrap(), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::Curves);
    }

    #[test]
    fn master_curve_acts_on_every_channel_and_warm_on_red_and_blue() {
        let img = flat(4, 4, [0.5, 0.5, 0.5]);
        let matte = run(&FilterKind::Curves.look(3).unwrap(), &img);
        assert!(matte.data[0].iter().all(|&v| v > 0.5));
        assert_eq!(matte.data[0][0], matte.data[0][2]);
        let warm = run(&FilterKind::Curves.look(4).unwrap(), &img).data[0];
        assert!(warm[0] > 0.5 && warm[2] < 0.5 && warm[1] == 0.5, "{warm:?}");
        // Black stays black with an S curve.
        let black = run(&FilterKind::Curves.look(2).unwrap(), &flat(2, 2, [0.0; 3]));
        assert_eq!(black.data[0], [0.0; 3]);
    }

    #[test]
    fn levels_stretch() {
        let mut p = Params::default();
        p.levels.shadows = 20.0;
        p.levels.highlights = 80.0;
        let out = run(&FilterParams::Curves(p), &flat(1, 1, [0.2, 0.5, 0.8])).data[0];
        assert!(out[0].abs() < 1e-6 && (out[1] - 0.5).abs() < 1e-3 && (out[2] - 1.0).abs() < 1e-6);
    }
}
