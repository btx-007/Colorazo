//! Pastel · `pastel` (BUILD_PLAN §6.47).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Strength, %.
pub const STRENGTH_RANGE: Range = pct(50.0);
/// Brightness, %.
pub const BRIGHTNESS_RANGE: Range = pct(30.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = signed(-40.0);
/// Softness, %.
pub const SOFTNESS_RANGE: Range = pct(40.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub strength: f32,
    pub brightness: f32,
    pub saturation: f32,
    pub softness: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            strength: STRENGTH_RANGE.default,
            brightness: BRIGHTNESS_RANGE.default,
            saturation: SATURATION_RANGE.default,
            softness: SOFTNESS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.softness = SOFTNESS_RANGE.clamp(self.softness);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider("softness", "Softness", SOFTNESS_RANGE),
];
