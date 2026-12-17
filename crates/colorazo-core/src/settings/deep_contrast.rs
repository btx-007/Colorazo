//! Deep Contrast · `deep_contrast` (BUILD_PLAN §6.15).

use super::controls::{slider, Control};
use super::Range;
use serde::{Deserialize, Serialize};

/// Fine local contrast, %.
pub const DETAIL_RANGE: Range = Range::new(0.0, 100.0, 50.0);
/// Broad local contrast and denser darks, %.
pub const DARK_CONTRAST_RANGE: Range = Range::new(0.0, 100.0, 50.0);
/// Brightness, %.
pub const BRIGHTNESS_RANGE: Range = Range::new(-100.0, 100.0, 0.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = Range::new(-100.0, 100.0, -20.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub detail: f32,
    pub dark_contrast: f32,
    pub brightness: f32,
    pub saturation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            detail: DETAIL_RANGE.default,
            dark_contrast: DARK_CONTRAST_RANGE.default,
            brightness: BRIGHTNESS_RANGE.default,
            saturation: SATURATION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.detail = DETAIL_RANGE.clamp(self.detail);
        self.dark_contrast = DARK_CONTRAST_RANGE.clamp(self.dark_contrast);
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("detail", "Detail", DETAIL_RANGE),
    slider("dark_contrast", "Dark Contrast", DARK_CONTRAST_RANGE),
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
];
