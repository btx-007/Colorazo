//! Autumn Warmth · `autumn` (BUILD_PLAN §6.38).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    Gold,
    Amber,
    Red,
}

impl Method {
    /// Target hue of the leaves, degrees.
    pub fn target_hue(self) -> f32 {
        match self {
            Method::Gold => 60.0,
            Method::Amber => 40.0,
            Method::Red => 20.0,
        }
    }
}

pub const STRENGTH_RANGE: Range = pct(50.0);
pub const SATURATION_RANGE: Range = signed(10.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub strength: f32,
    pub saturation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::Gold,
            strength: STRENGTH_RANGE.default,
            saturation: SATURATION_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[("gold", "Gold"), ("amber", "Amber"), ("red", "Red")],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
];
