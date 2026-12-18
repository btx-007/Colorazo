//! Dodge & Burn · `dodge_burn` (filter 64, after the plan's 63; the user's idea, 2026-12-17). The pixel
//! maths and the ranges are shared with Silverazo (`azo_core::filters::dodge_burn`,
//! `azo_core::settings::DODGE_BURN_*`).

use super::controls::{slider, Control};
use super::Range;
use azo_core::settings::{
    DodgeBurnValues, DODGE_BURN_SIZE_RANGE, DODGE_BURN_STRENGTH_RANGE, DODGE_BURN_THRESHOLD_RANGE,
};
use serde::{Deserialize, Serialize};

/// Burn (darker spots) and Dodge (brighter spots), %.
pub const STRENGTH_RANGE: Range = Range::new(
    DODGE_BURN_STRENGTH_RANGE.min,
    DODGE_BURN_STRENGTH_RANGE.max,
    DODGE_BURN_STRENGTH_RANGE.default,
);
/// Spot size, % of the short side.
pub const SIZE_RANGE: Range = Range::new(
    DODGE_BURN_SIZE_RANGE.min,
    DODGE_BURN_SIZE_RANGE.max,
    DODGE_BURN_SIZE_RANGE.default,
);
/// Threshold: how clearly a spot must differ from its surroundings, %.
pub const THRESHOLD_RANGE: Range = Range::new(
    DODGE_BURN_THRESHOLD_RANGE.min,
    DODGE_BURN_THRESHOLD_RANGE.max,
    DODGE_BURN_THRESHOLD_RANGE.default,
);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub burn: f32,
    pub dodge: f32,
    pub size: f32,
    pub threshold: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            burn: STRENGTH_RANGE.default,
            dodge: STRENGTH_RANGE.default,
            size: SIZE_RANGE.default,
            threshold: THRESHOLD_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.burn = STRENGTH_RANGE.clamp(self.burn);
        self.dodge = STRENGTH_RANGE.clamp(self.dodge);
        self.size = SIZE_RANGE.clamp(self.size);
        self.threshold = THRESHOLD_RANGE.clamp(self.threshold);
    }

    /// The shared filter's values.
    pub fn values(&self) -> DodgeBurnValues {
        DodgeBurnValues {
            burn: self.burn,
            dodge: self.dodge,
            size: self.size,
            threshold: self.threshold,
        }
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("burn", "Burn", STRENGTH_RANGE),
    slider("dodge", "Dodge", STRENGTH_RANGE),
    slider("size", "Size", SIZE_RANGE),
    slider("threshold", "Threshold", THRESHOLD_RANGE),
];
