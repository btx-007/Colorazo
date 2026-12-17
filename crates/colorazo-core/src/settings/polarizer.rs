//! Polarizer · `polarizer` (BUILD_PLAN §6.49).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Strength, %.
pub const STRENGTH_RANGE: Range = pct(50.0);
/// Filter rotation, degrees (moves the darkened hue).
pub const ROTATION_RANGE: Range = Range::new(0.0, 180.0, 90.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub strength: f32,
    pub rotation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            strength: STRENGTH_RANGE.default,
            rotation: ROTATION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.rotation = ROTATION_RANGE.clamp(self.rotation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("rotation", "Rotation", ROTATION_RANGE),
];
