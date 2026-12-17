//! Paper & Ink · `paper_ink` (BUILD_PLAN §6.40).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    WarmPaper,
    CoolPaper,
    BrownInk,
    BlueInk,
    GreenInk,
    Plum,
}

impl Style {
    pub const ALL: [Style; 6] = [
        Style::WarmPaper,
        Style::CoolPaper,
        Style::BrownInk,
        Style::BlueInk,
        Style::GreenInk,
        Style::Plum,
    ];

    /// (ink hue, ink saturation, paper hue, paper saturation).
    pub fn colours(self) -> (f32, f32, f32, f32) {
        match self {
            Style::WarmPaper => (30.0, 0.30, 45.0, 0.12),
            Style::CoolPaper => (220.0, 0.30, 200.0, 0.08),
            Style::BrownInk => (25.0, 0.45, 40.0, 0.10),
            Style::BlueInk => (225.0, 0.45, 50.0, 0.08),
            Style::GreenInk => (140.0, 0.35, 60.0, 0.10),
            Style::Plum => (300.0, 0.35, 35.0, 0.10),
        }
    }
}

pub const STRENGTH_RANGE: Range = pct(60.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub style: Style,
    pub strength: f32,
    pub brightness: f32,
    pub contrast: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            style: Style::WarmPaper,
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
        key: "style",
        label: "Style",
        options: &[
            ("warm_paper", "Warm Paper"),
            ("cool_paper", "Cool Paper"),
            ("brown_ink", "Brown Ink"),
            ("blue_ink", "Blue Ink"),
            ("green_ink", "Green Ink"),
            ("plum", "Plum"),
        ],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
];
