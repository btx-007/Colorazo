//! Bleach Bypass · `bleach_bypass` (BUILD_PLAN §6.4).

use super::controls::{slider, Control};
use super::Range;
use serde::{Deserialize, Serialize};

/// Brightness, %.
pub const BRIGHTNESS_RANGE: Range = Range::new(-100.0, 100.0, 0.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = Range::new(-100.0, 100.0, -40.0);
/// Strength of the silver-retention overlay, %.
pub const GLOBAL_CONTRAST_RANGE: Range = Range::new(0.0, 100.0, 50.0);
/// Local contrast, %.
pub const LOCAL_CONTRAST_RANGE: Range = Range::new(0.0, 100.0, 40.0);
/// Warm / cool after the effect, % (look 04 Cool; not in the guide's slider list).
pub const WARMTH_RANGE: Range = Range::new(-100.0, 100.0, 0.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub brightness: f32,
    pub saturation: f32,
    pub global_contrast: f32,
    pub local_contrast: f32,
    pub warmth: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            brightness: BRIGHTNESS_RANGE.default,
            saturation: SATURATION_RANGE.default,
            global_contrast: GLOBAL_CONTRAST_RANGE.default,
            local_contrast: LOCAL_CONTRAST_RANGE.default,
            warmth: WARMTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.global_contrast = GLOBAL_CONTRAST_RANGE.clamp(self.global_contrast);
        self.local_contrast = LOCAL_CONTRAST_RANGE.clamp(self.local_contrast);
        self.warmth = WARMTH_RANGE.clamp(self.warmth);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider("global_contrast", "Global Contrast", GLOBAL_CONTRAST_RANGE),
    slider("local_contrast", "Local Contrast", LOCAL_CONTRAST_RANGE),
    slider("warmth", "Warmth", WARMTH_RANGE),
];
