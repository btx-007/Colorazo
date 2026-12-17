//! Old Photo · `old_photo` (BUILD_PLAN §6.45).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    SepiaPrint,
    SilverPrint,
    SaltPrint,
    EarlyColor,
    FadedColor,
    YellowedColor,
}

impl Style {
    pub const ALL: [Style; 6] = [
        Style::SepiaPrint,
        Style::SilverPrint,
        Style::SaltPrint,
        Style::EarlyColor,
        Style::FadedColor,
        Style::YellowedColor,
    ];
}

pub const STRENGTH_RANGE: Range = pct(80.0);
pub const FADE_RANGE: Range = pct(40.0);
pub const GRAIN_RANGE: Range = pct(30.0);
pub const VIGNETTE_RANGE: Range = pct(30.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub style: Style,
    pub strength: f32,
    pub fade: f32,
    pub grain: f32,
    pub vignette: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            style: Style::SepiaPrint,
            strength: STRENGTH_RANGE.default,
            fade: FADE_RANGE.default,
            grain: GRAIN_RANGE.default,
            vignette: VIGNETTE_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.fade = FADE_RANGE.clamp(self.fade);
        self.grain = GRAIN_RANGE.clamp(self.grain);
        self.vignette = VIGNETTE_RANGE.clamp(self.vignette);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "style",
        label: "Style",
        options: &[
            ("sepia_print", "Sepia Print"),
            ("silver_print", "Silver Print"),
            ("salt_print", "Salt Print"),
            ("early_color", "Early Color"),
            ("faded_color", "Faded Color"),
            ("yellowed_color", "Yellowed Color"),
        ],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("fade", "Fade", FADE_RANGE),
    slider("grain", "Grain", GRAIN_RANGE),
    slider("vignette", "Vignette", VIGNETTE_RANGE),
];
