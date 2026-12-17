//! Two-Color Filter · `bicolor` (BUILD_PLAN §6.2).

use super::controls::{Control, GRADIENT};
use super::*;
use serde::{Deserialize, Serialize};

/// The colour pair (upper hue, lower hue).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Set {
    #[default]
    CoolWarm,
    Moss,
    VioletRose,
    TealMagenta,
    SkySand,
    GreenBrown,
}

impl Set {
    pub const ALL: [Set; 6] = [
        Set::CoolWarm,
        Set::Moss,
        Set::VioletRose,
        Set::TealMagenta,
        Set::SkySand,
        Set::GreenBrown,
    ];

    /// (upper hue, lower hue) in degrees.
    pub fn hues(self) -> (f32, f32) {
        match self {
            Set::CoolWarm => (215.0, 35.0),
            Set::Moss => (75.0, 40.0),
            Set::VioletRose => (275.0, 330.0),
            Set::TealMagenta => (180.0, 320.0),
            Set::SkySand => (200.0, 45.0),
            Set::GreenBrown => (110.0, 25.0),
        }
    }
}

/// Variation 1..4 → colour saturation.
pub const VARIATION_SATURATION: [f32; 4] = [0.20, 0.35, 0.50, 0.65];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub set: Set,
    /// 1..4.
    pub variation: u8,
    #[serde(flatten)]
    pub gradient: GradientParams,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            set: Set::CoolWarm,
            variation: 1,
            gradient: GradientParams::default(),
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.variation = self.variation.clamp(1, 4);
        self.gradient.clamp();
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "set",
        label: "Set",
        options: &[
            ("cool_warm", "Cool Warm"),
            ("moss", "Moss"),
            ("violet_rose", "Violet Rose"),
            ("teal_magenta", "Teal Magenta"),
            ("sky_sand", "Sky Sand"),
            ("green_brown", "Green Brown"),
        ],
    },
    Control::Custom {
        key: "variation",
        widget: "variation",
    },
    GRADIENT[0],
    GRADIENT[1],
    GRADIENT[2],
];
