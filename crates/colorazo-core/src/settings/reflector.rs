//! Reflector · `reflector` (BUILD_PLAN §6.52).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Light {
    Gold,
    #[default]
    SoftGold,
    Silver,
}

impl Light {
    /// Colour of the reflected light (linear RGB).
    pub fn colour(self) -> [f32; 3] {
        match self {
            Light::Gold => [1.0, 0.85, 0.55],
            Light::SoftGold => [1.0, 0.92, 0.75],
            Light::Silver => [0.95, 0.97, 1.0],
        }
    }
}

pub const STRENGTH_RANGE: Range = pct(50.0);
pub const FALLOFF_RANGE: Range = pct(50.0);
pub const ANGLE_RANGE: Range = hue_range(0.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub light: Light,
    pub strength: f32,
    pub falloff: f32,
    /// Where the reflector is, as fractions of width / height.
    pub source: [f32; 2],
    /// Direction the light travels, degrees (0 = to the right, 90 = down).
    pub angle: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            light: Light::SoftGold,
            strength: STRENGTH_RANGE.default,
            falloff: FALLOFF_RANGE.default,
            source: [0.15, 0.5],
            angle: ANGLE_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.falloff = FALLOFF_RANGE.clamp(self.falloff);
        self.source = self.source.map(|v| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.5
            }
        });
        self.angle = ANGLE_RANGE.clamp(self.angle);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "light",
        label: "Light",
        options: &[
            ("gold", "Gold"),
            ("soft_gold", "Soft Gold"),
            ("silver", "Silver"),
        ],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("falloff", "Falloff", FALLOFF_RANGE),
    Control::Point {
        key: "source",
        label: "Source",
    },
    slider("angle", "Angle", ANGLE_RANGE),
];
