//! Film Grain · `film_grain` (BUILD_PLAN §6.24): the shared "original grain" engine on Oklab L, plus
//! optional chroma grain.

use super::controls::{slider, Control};
use serde::{Deserialize, Serialize};

/// Grain per pixel: 500 = finest (no visible grain), lower = coarser.
pub const GRAIN_PER_PIXEL_RANGE: super::Range = super::Range::new(0.0, 500.0, 300.0);
/// Hardness, %.
pub const HARDNESS_RANGE: super::Range = super::Range::new(0.0, 100.0, 40.0);
/// Colour grain, %: independent grain on Oklab a and b.
pub const COLOR_GRAIN_RANGE: super::Range = super::Range::new(0.0, 100.0, 0.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub grain_per_pixel: f32,
    pub hardness: f32,
    pub color_grain: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            grain_per_pixel: GRAIN_PER_PIXEL_RANGE.default,
            hardness: HARDNESS_RANGE.default,
            color_grain: COLOR_GRAIN_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.grain_per_pixel = GRAIN_PER_PIXEL_RANGE.clamp(self.grain_per_pixel);
        self.hardness = HARDNESS_RANGE.clamp(self.hardness);
        self.color_grain = COLOR_GRAIN_RANGE.clamp(self.color_grain);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("grain_per_pixel", "Grain Per Pixel", GRAIN_PER_PIXEL_RANGE),
    slider("hardness", "Hardness", HARDNESS_RANGE),
    slider("color_grain", "Color Grain", COLOR_GRAIN_RANGE),
];
