//! Graduated Custom · `grad_custom` (BUILD_PLAN §6.33).

use super::controls::{hue, slider, Control, GRADIENT};
use super::*;
use serde::{Deserialize, Serialize};

pub const UPPER_HUE_RANGE: Range = hue_range(215.0);
pub const UPPER_STRENGTH_RANGE: Range = pct(40.0);
pub const LOWER_HUE_RANGE: Range = hue_range(40.0);
pub const LOWER_STRENGTH_RANGE: Range = PCT_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub upper_hue: f32,
    pub upper_strength: f32,
    pub lower_hue: f32,
    pub lower_strength: f32,
    #[serde(flatten)]
    pub gradient: GradientParams,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            upper_hue: UPPER_HUE_RANGE.default,
            upper_strength: UPPER_STRENGTH_RANGE.default,
            lower_hue: LOWER_HUE_RANGE.default,
            lower_strength: LOWER_STRENGTH_RANGE.default,
            gradient: GradientParams::default(),
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.upper_hue = UPPER_HUE_RANGE.clamp(self.upper_hue);
        self.upper_strength = UPPER_STRENGTH_RANGE.clamp(self.upper_strength);
        self.lower_hue = LOWER_HUE_RANGE.clamp(self.lower_hue);
        self.lower_strength = LOWER_STRENGTH_RANGE.clamp(self.lower_strength);
        self.gradient.clamp();
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    hue("upper_hue", "Upper Hue", UPPER_HUE_RANGE),
    slider("upper_strength", "Upper Strength", UPPER_STRENGTH_RANGE),
    hue("lower_hue", "Lower Hue", LOWER_HUE_RANGE),
    slider("lower_strength", "Lower Strength", LOWER_STRENGTH_RANGE),
    GRADIENT[0],
    GRADIENT[1],
    GRADIENT[2],
];
