//! Graduated Color · `grad_color` (BUILD_PLAN §6.30).

use super::controls::{slider, Control, GRADIENT};
use super::*;
use serde::{Deserialize, Serialize};

/// The glass filter colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlassColor {
    #[default]
    BlueSky,
    Tobacco,
    Orange,
    Sunset,
    Green,
    Magenta,
    Coral,
    Gray,
}

impl GlassColor {
    pub const ALL: [GlassColor; 8] = [
        GlassColor::BlueSky,
        GlassColor::Tobacco,
        GlassColor::Orange,
        GlassColor::Sunset,
        GlassColor::Green,
        GlassColor::Magenta,
        GlassColor::Coral,
        GlassColor::Gray,
    ];

    /// (hue degrees, saturation 0..1).
    pub fn hue_sat(self) -> (f32, f32) {
        match self {
            GlassColor::BlueSky => (210.0, 0.6),
            GlassColor::Tobacco => (30.0, 0.55),
            GlassColor::Orange => (25.0, 0.8),
            GlassColor::Sunset => (15.0, 0.7),
            GlassColor::Green => (110.0, 0.5),
            GlassColor::Magenta => (310.0, 0.5),
            GlassColor::Coral => (5.0, 0.55),
            GlassColor::Gray => (0.0, 0.0),
        }
    }
}

pub const STRENGTH_RANGE: Range = pct(50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub color: GlassColor,
    pub strength: f32,
    #[serde(flatten)]
    pub gradient: GradientParams,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            color: GlassColor::BlueSky,
            strength: STRENGTH_RANGE.default,
            gradient: GradientParams::default(),
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.gradient.clamp();
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "color",
        label: "Color",
        options: &[
            ("blue_sky", "Blue Sky"),
            ("tobacco", "Tobacco"),
            ("orange", "Orange"),
            ("sunset", "Sunset"),
            ("green", "Green"),
            ("magenta", "Magenta"),
            ("coral", "Coral"),
            ("gray", "Gray"),
        ],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    GRADIENT[0],
    GRADIENT[1],
    GRADIENT[2],
];
