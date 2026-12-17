//! Graduated ND · `grad_nd` (BUILD_PLAN §6.32).

use super::controls::{slider, Control, GRADIENT};
use super::*;
use serde::{Deserialize, Serialize};

/// Exposure change of the upper part, % (−100 = −1.5 stops).
pub const UPPER_RANGE: Range = signed(-50.0);
/// Exposure change of the lower part, %.
pub const LOWER_RANGE: Range = SIGNED_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub upper: f32,
    pub lower: f32,
    #[serde(flatten)]
    pub gradient: GradientParams,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            upper: UPPER_RANGE.default,
            lower: LOWER_RANGE.default,
            gradient: GradientParams::default(),
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.upper = UPPER_RANGE.clamp(self.upper);
        self.lower = LOWER_RANGE.clamp(self.lower);
        self.gradient.clamp();
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("upper", "Upper", UPPER_RANGE),
    slider("lower", "Lower", LOWER_RANGE),
    GRADIENT[0],
    GRADIENT[1],
    GRADIENT[2],
];
