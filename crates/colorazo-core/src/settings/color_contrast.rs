//! Color Contrast · `color_contrast` (BUILD_PLAN §6.11).

use super::controls::{hue, slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Hue that is lightened (its opposite is darkened), degrees.
pub const HUE_RANGE: Range = hue_range(30.0);
/// Contrast, %.
pub const CONTRAST_RANGE: Range = pct(50.0);
/// Brightness, %.
pub const BRIGHTNESS_RANGE: Range = SIGNED_RANGE;
/// Saturation, %.
pub const SATURATION_RANGE: Range = SIGNED_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub hue: f32,
    pub contrast: f32,
    pub brightness: f32,
    pub saturation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            hue: HUE_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            brightness: BRIGHTNESS_RANGE.default,
            saturation: SATURATION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.hue = HUE_RANGE.clamp(self.hue);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    hue("hue", "Hue", HUE_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
];
