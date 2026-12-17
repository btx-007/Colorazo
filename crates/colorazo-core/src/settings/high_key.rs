//! High Key · `high_key` (BUILD_PLAN §6.36).

use super::controls::{slider, Control};
use super::Range;
use serde::{Deserialize, Serialize};

/// How far tones are pushed toward white, %.
pub const BRIGHTNESS_RANGE: Range = Range::new(0.0, 100.0, 50.0);
/// Contrast, %.
pub const CONTRAST_RANGE: Range = Range::new(-100.0, 100.0, -30.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = Range::new(-100.0, 100.0, -20.0);
/// Keeps the darkest tones dark, %.
pub const BLACK_PROTECTION_RANGE: Range = Range::new(0.0, 100.0, 30.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub black_protection: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            brightness: BRIGHTNESS_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            saturation: SATURATION_RANGE.default,
            black_protection: BLACK_PROTECTION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.black_protection = BLACK_PROTECTION_RANGE.clamp(self.black_protection);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider(
        "black_protection",
        "Black Protection",
        BLACK_PROTECTION_RANGE,
    ),
];
