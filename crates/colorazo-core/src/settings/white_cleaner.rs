//! White Cleaner · `white_cleaner` (BUILD_PLAN §6.63).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Strength, %.
pub const STRENGTH_RANGE: Range = pct(50.0);
/// Lightness above which whites are cleaned, %.
pub const THRESHOLD_RANGE: Range = pct(60.0);
/// How far into weak colours it reaches, %.
pub const REACH_RANGE: Range = pct(30.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub strength: f32,
    pub threshold: f32,
    pub reach: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            strength: STRENGTH_RANGE.default,
            threshold: THRESHOLD_RANGE.default,
            reach: REACH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.threshold = THRESHOLD_RANGE.clamp(self.threshold);
        self.reach = REACH_RANGE.clamp(self.reach);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("threshold", "Threshold", THRESHOLD_RANGE),
    slider("reach", "Reach", REACH_RANGE),
];
