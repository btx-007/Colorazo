//! Two-Color Custom · `bicolor_custom` (BUILD_PLAN §6.3).

use super::controls::{hue, slider, Control, GRADIENT};
use super::*;
use serde::{Deserialize, Serialize};

/// Hue of the upper colour, degrees.
pub const UPPER_HUE_RANGE: Range = hue_range(210.0);
/// Hue of the lower colour, degrees.
pub const LOWER_HUE_RANGE: Range = hue_range(40.0);
/// Strength, % (= colour saturation 0..0.8).
pub const STRENGTH_RANGE: Range = pct(50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub upper_hue: f32,
    pub lower_hue: f32,
    pub strength: f32,
    #[serde(flatten)]
    pub gradient: GradientParams,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            upper_hue: UPPER_HUE_RANGE.default,
            lower_hue: LOWER_HUE_RANGE.default,
            strength: STRENGTH_RANGE.default,
            gradient: GradientParams::default(),
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.upper_hue = UPPER_HUE_RANGE.clamp(self.upper_hue);
        self.lower_hue = LOWER_HUE_RANGE.clamp(self.lower_hue);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.gradient.clamp();
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    hue("upper_hue", "Upper Hue", UPPER_HUE_RANGE),
    hue("lower_hue", "Lower Hue", LOWER_HUE_RANGE),
    slider("strength", "Strength", STRENGTH_RANGE),
    GRADIENT[0],
    GRADIENT[1],
    GRADIENT[2],
];
