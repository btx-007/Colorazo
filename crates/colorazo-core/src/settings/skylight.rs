//! Skylight · `skylight` (BUILD_PLAN §6.55).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Strength, %.
pub const STRENGTH_RANGE: Range = pct(25.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub strength: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            strength: STRENGTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[slider("strength", "Strength", STRENGTH_RANGE)];
