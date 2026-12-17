//! Color Overlay · `color_overlay` (BUILD_PLAN §6.9).

use super::controls::{hue, slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Overlay hue, degrees.
pub const HUE_RANGE: Range = hue_range(35.0);
/// Overlay colour saturation, %.
pub const COLOR_SATURATION_RANGE: Range = pct(60.0);
/// Strength, %.
pub const STRENGTH_RANGE: Range = pct(40.0);
/// Saturation of the original, %.
pub const ORIGINAL_SATURATION_RANGE: Range = SIGNED_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub hue: f32,
    pub color_saturation: f32,
    pub strength: f32,
    pub original_saturation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            hue: HUE_RANGE.default,
            color_saturation: COLOR_SATURATION_RANGE.default,
            strength: STRENGTH_RANGE.default,
            original_saturation: ORIGINAL_SATURATION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.hue = HUE_RANGE.clamp(self.hue);
        self.color_saturation = COLOR_SATURATION_RANGE.clamp(self.color_saturation);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.original_saturation = ORIGINAL_SATURATION_RANGE.clamp(self.original_saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    hue("hue", "Hue", HUE_RANGE),
    slider(
        "color_saturation",
        "Color Saturation",
        COLOR_SATURATION_RANGE,
    ),
    slider("strength", "Strength", STRENGTH_RANGE),
    slider(
        "original_saturation",
        "Original Saturation",
        ORIGINAL_SATURATION_RANGE,
    ),
];
