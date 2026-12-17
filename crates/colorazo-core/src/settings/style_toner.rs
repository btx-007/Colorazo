//! Style Toner · `style_toner` (BUILD_PLAN §6.48).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    CoolSteel,
    WarmGold,
    CyanPrint,
    SepiaColor,
    Rose,
    TealOrange,
}

impl Style {
    pub const ALL: [Style; 6] = [
        Style::CoolSteel,
        Style::WarmGold,
        Style::CyanPrint,
        Style::SepiaColor,
        Style::Rose,
        Style::TealOrange,
    ];

    /// (shadow hue, highlight hue, saturation factor, contrast %).
    pub fn recipe(self) -> (f32, f32, f32, f32) {
        match self {
            Style::CoolSteel => (220.0, 200.0, 0.8, 10.0),
            Style::WarmGold => (30.0, 50.0, 1.0, 5.0),
            Style::CyanPrint => (190.0, 190.0, 0.6, 15.0),
            Style::SepiaColor => (30.0, 40.0, 0.7, 0.0),
            Style::Rose => (330.0, 20.0, 0.9, -5.0),
            Style::TealOrange => (190.0, 30.0, 1.1, 10.0),
        }
    }
}

/// Variation 1..4 → tint amount.
pub const VARIATION_TINT: [f32; 4] = [0.15, 0.25, 0.35, 0.45];
pub const STRENGTH_RANGE: Range = pct(60.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub style: Style,
    /// 1..4.
    pub variation: u8,
    pub strength: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            style: Style::CoolSteel,
            variation: 2,
            strength: STRENGTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.variation = self.variation.clamp(1, 4);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "style",
        label: "Style",
        options: &[
            ("cool_steel", "Cool Steel"),
            ("warm_gold", "Warm Gold"),
            ("cyan_print", "Cyan Print"),
            ("sepia_color", "Sepia Color"),
            ("rose", "Rose"),
            ("teal_orange", "Teal Orange"),
        ],
    },
    Control::Custom {
        key: "variation",
        widget: "variation",
    },
    slider("strength", "Strength", STRENGTH_RANGE),
];
