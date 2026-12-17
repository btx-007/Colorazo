//! Low Key · `low_key` (BUILD_PLAN §6.42).

use super::controls::{slider, Control};
use super::Range;
use serde::{Deserialize, Serialize};

/// How far tones are pushed toward black, %.
pub const DARKNESS_RANGE: Range = Range::new(0.0, 100.0, 50.0);
/// Contrast, %.
pub const CONTRAST_RANGE: Range = Range::new(-100.0, 100.0, -20.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = Range::new(-100.0, 100.0, -20.0);
/// Keeps the brightest tones bright, %.
pub const HIGHLIGHT_PROTECTION_RANGE: Range = Range::new(0.0, 100.0, 40.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub darkness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub highlight_protection: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            darkness: DARKNESS_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            saturation: SATURATION_RANGE.default,
            highlight_protection: HIGHLIGHT_PROTECTION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.darkness = DARKNESS_RANGE.clamp(self.darkness);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.highlight_protection = HIGHLIGHT_PROTECTION_RANGE.clamp(self.highlight_protection);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("darkness", "Darkness", DARKNESS_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider(
        "highlight_protection",
        "Highlight Protection",
        HIGHLIGHT_PROTECTION_RANGE,
    ),
];
