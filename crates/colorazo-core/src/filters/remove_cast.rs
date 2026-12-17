//! Remove Color Cast · `remove_cast` (BUILD_PLAN §6.53, guide p.320). Auto mode needs whole-image statistics;
//! the plug-in offers Picked mode only.
//!
//! Cast `(ca, cb)`: Auto = mean Oklab a, b of the pixels with chroma `C < 0.08` (measured on the proxy);
//! Picked = the picked colour. `a −= t·ca·max(0, 1 − C/0.3)`, same for b (strong colours are left alone); then
//! brightness.

use super::{brighten, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::remove_cast::{Mode, Params};
use crate::space::{fit, from_oklab, map_image, oklab, ImageE};
use crate::stats::Stats;

pub const INFO: FilterInfo = FilterInfo {
    id: "remove_cast",
    name: "Remove Color Cast",
    name_key: "filter.remove_cast",
    page: 320,
    blend_allowed: true,
    plugin_safe: true,
    needs_stats: true,
    looks: &["Auto", "Half"],
};

/// Pixels below this chroma are measured as "should be neutral".
pub const NEUTRAL_CHROMA: f32 = 0.08;
/// Chroma at which the correction fades out.
pub const FADE_CHROMA: f32 = 0.3;

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            strength: 50.0,
            ..d
        },
        _ => return None,
    })
}

/// Mean Oklab a, b of the near-neutral pixels.
pub fn cast_of(img: &ImageE) -> [f32; 2] {
    let (mut sa, mut sb, mut n) = (0.0f64, 0.0f64, 0usize);
    for q in &img.data {
        let [_, a, b] = oklab(*q);
        if libm::sqrtf(a * a + b * b) < NEUTRAL_CHROMA {
            sa += a as f64;
            sb += b as f64;
            n += 1;
        }
    }
    if n == 0 {
        [0.0, 0.0]
    } else {
        [(sa / n as f64) as f32, (sb / n as f64) as f32]
    }
}

pub fn apply(img: &ImageE, p: &Params, _ctx: &FilterCtx, stats: Option<&Stats>) -> ImageE {
    let t = p.strength / 100.0;
    let cast = match p.mode {
        Mode::Picked => p.picked,
        Mode::Auto if t > 0.0 => Some(match stats {
            Some(s) if s.values.len() == 2 => [s.values[0], s.values[1]],
            _ => cast_of(img),
        }),
        Mode::Auto => None,
    };
    let cur = match cast {
        Some([ca, cb]) if t > 0.0 && (ca != 0.0 || cb != 0.0) => map_image(img, |px| {
            let [l, a, b] = oklab(px);
            let k = t * (1.0 - libm::sqrtf(a * a + b * b) / FADE_CHROMA).max(0.0);
            if k == 0.0 {
                return px;
            }
            fit(from_oklab([l, a - k * ca, b - k * cb]))
        }),
        _ => img.clone(),
    };
    brighten(cur, p.brightness)
}

pub fn measure(img: &ImageE, p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    (p.mode == Mode::Auto && p.strength > 0.0).then(|| Stats {
        values: cast_of(img).to_vec(),
    })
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
        assert_eq!(run(&FilterParams::RemoveCast(p), &img), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::RemoveCast);
    }

    /// BUILD_PLAN §12 phase 3: the mean cast of a tinted grey card drops by at least 90 %.
    #[test]
    fn removes_the_cast_of_a_grey_card() {
        let mut img = photo(40, 30);
        // A tinted grey card filling the left half.
        for y in 0..30 {
            for x in 0..20 {
                img.data[y * 40 + x] = [0.52, 0.5, 0.47];
            }
        }
        let card = |im: &ImageE| {
            let [_, a, b] = oklab(im.data[5 * 40 + 5]);
            libm::sqrtf(a * a + b * b)
        };
        let before = card(&img);
        // Picked from the card.
        let [_, a, b] = oklab(img.data[0]);
        let p = FilterParams::RemoveCast(Params {
            mode: Mode::Picked,
            picked: Some([a, b]),
            ..Params::default()
        });
        assert!(card(&run(&p, &img)) <= 0.1 * before, "picked");
        // Auto on a mostly grey image.
        let grey = flat(20, 20, [0.52, 0.5, 0.47]);
        let auto = run(&FilterKind::RemoveCast.look(0).unwrap(), &grey);
        let [_, a1, b1] = oklab(auto.data[0]);
        assert!(libm::sqrtf(a1 * a1 + b1 * b1) <= 0.1 * before, "auto");
    }
}
