//! Light Balance · `light_balance` (BUILD_PLAN §6.13).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Which way the light is corrected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Daylight → tungsten: cooler.
    Cool,
    /// Tungsten → daylight: warmer.
    #[default]
    Warm,
}

pub const STRENGTH_RANGE: Range = pct(50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub direction: Direction,
    pub strength: f32,
    pub brightness: f32,
    pub contrast: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            direction: Direction::Warm,
            strength: STRENGTH_RANGE.default,
            brightness: SIGNED_RANGE.default,
            contrast: SIGNED_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
        self.contrast = SIGNED_RANGE.clamp(self.contrast);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "direction",
        label: "Direction",
        options: &[("cool", "Cool"), ("warm", "Warm")],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
];
