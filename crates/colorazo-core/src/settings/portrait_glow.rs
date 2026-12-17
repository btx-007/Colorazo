//! Portrait Glow · `portrait_glow` (BUILD_PLAN §6.28).

use super::*;
use serde::{Deserialize, Serialize};

/// Glow, %.
pub const GLOW_RANGE: Range = pct(50.0);
/// Saturation, %.
pub const SATURATION_RANGE: Range = SIGNED_RANGE;
/// Warmth of the glow, %.
pub const GLOW_WARMTH_RANGE: Range = SIGNED_RANGE;
/// Glow size, %.
pub const SOFTNESS_RANGE: Range = pct(40.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub glow: f32,
    pub saturation: f32,
    pub glow_warmth: f32,
    pub softness: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            glow: GLOW_RANGE.default,
            saturation: SATURATION_RANGE.default,
            glow_warmth: GLOW_WARMTH_RANGE.default,
            softness: SOFTNESS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.glow = GLOW_RANGE.clamp(self.glow);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.glow_warmth = GLOW_WARMTH_RANGE.clamp(self.glow_warmth);
        self.softness = SOFTNESS_RANGE.clamp(self.softness);
    }
}
