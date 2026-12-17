//! Vibrance & Warmth · `vibrance_warmth` (BUILD_PLAN §6.5).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Saturation, %.
pub const SATURATION_RANGE: Range = SIGNED_RANGE;
/// Vibrance: raises low saturations most, %.
pub const VIBRANCE_RANGE: Range = signed(25.0);
/// Warm (+) or cool (−), %.
pub const WARMTH_RANGE: Range = signed(15.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub saturation: f32,
    pub vibrance: f32,
    pub warmth: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            saturation: SATURATION_RANGE.default,
            vibrance: VIBRANCE_RANGE.default,
            warmth: WARMTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.vibrance = VIBRANCE_RANGE.clamp(self.vibrance);
        self.warmth = WARMTH_RANGE.clamp(self.warmth);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider("vibrance", "Vibrance", VIBRANCE_RANGE),
    slider("warmth", "Warmth", WARMTH_RANGE),
];
