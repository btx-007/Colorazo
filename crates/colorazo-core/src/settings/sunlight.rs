//! Sunlight · `sunlight` (BUILD_PLAN §6.57).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Light strength, %.
pub const LIGHT_STRENGTH_RANGE: Range = pct(50.0);
/// Warmth of the light, %.
pub const TEMPERATURE_RANGE: Range = pct(50.0);
/// Brightness, %.
pub const BRIGHTNESS_RANGE: Range = SIGNED_RANGE;
/// Contrast, %.
pub const CONTRAST_RANGE: Range = signed(10.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = signed(10.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub light_strength: f32,
    pub temperature: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            light_strength: LIGHT_STRENGTH_RANGE.default,
            temperature: TEMPERATURE_RANGE.default,
            brightness: BRIGHTNESS_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            saturation: SATURATION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.light_strength = LIGHT_STRENGTH_RANGE.clamp(self.light_strength);
        self.temperature = TEMPERATURE_RANGE.clamp(self.temperature);
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("light_strength", "Light Strength", LIGHT_STRENGTH_RANGE),
    slider("temperature", "Temperature", TEMPERATURE_RANGE),
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
];
