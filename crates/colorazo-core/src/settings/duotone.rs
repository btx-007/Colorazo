//! Duotone · `duotone` (BUILD_PLAN §6.18).

use super::controls::{hue, slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Ink hue, degrees.
pub const HUE_RANGE: Range = hue_range(35.0);
/// Ink saturation, %.
pub const COLOR_SATURATION_RANGE: Range = pct(50.0);
/// Glow, %.
pub const BLUR_RANGE: Range = pct(30.0);
/// How much of the original colour comes back, %.
pub const ORIGINAL_COLOR_RANGE: Range = pct(30.0);
/// Contrast, %.
pub const CONTRAST_RANGE: Range = SIGNED_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub hue: f32,
    pub color_saturation: f32,
    pub blur: f32,
    pub original_color: f32,
    pub contrast: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            hue: HUE_RANGE.default,
            color_saturation: COLOR_SATURATION_RANGE.default,
            blur: BLUR_RANGE.default,
            original_color: ORIGINAL_COLOR_RANGE.default,
            contrast: CONTRAST_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.hue = HUE_RANGE.clamp(self.hue);
        self.color_saturation = COLOR_SATURATION_RANGE.clamp(self.color_saturation);
        self.blur = BLUR_RANGE.clamp(self.blur);
        self.original_color = ORIGINAL_COLOR_RANGE.clamp(self.original_color);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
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
    slider("blur", "Blur", BLUR_RANGE),
    slider("original_color", "Original Color", ORIGINAL_COLOR_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
];
