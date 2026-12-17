//! Muted Morning · `muted_morning` (BUILD_PLAN §6.44).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MorningColor {
    #[default]
    Neutral,
    Green,
    Brown,
    Violet,
}

impl MorningColor {
    /// Tint (hue, saturation), `None` = no tint.
    pub fn tint(self) -> Option<(f32, f32)> {
        match self {
            MorningColor::Neutral => None,
            MorningColor::Green => Some((110.0, 0.5)),
            MorningColor::Brown => Some((30.0, 0.45)),
            MorningColor::Violet => Some((280.0, 0.5)),
        }
    }
}

pub const GRAIN_RANGE: Range = pct(30.0);
pub const CONTRAST_RANGE: Range = signed(-30.0);
pub const SATURATION_RANGE: Range = signed(-40.0);
pub const SOFTNESS_RANGE: Range = pct(30.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub color: MorningColor,
    pub grain: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub softness: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            color: MorningColor::Neutral,
            grain: GRAIN_RANGE.default,
            brightness: SIGNED_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            saturation: SATURATION_RANGE.default,
            softness: SOFTNESS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.grain = GRAIN_RANGE.clamp(self.grain);
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.softness = SOFTNESS_RANGE.clamp(self.softness);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "color",
        label: "Color",
        options: &[
            ("neutral", "Neutral"),
            ("green", "Green"),
            ("brown", "Brown"),
            ("violet", "Violet"),
        ],
    },
    slider("grain", "Grain", GRAIN_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider("softness", "Softness", SOFTNESS_RANGE),
];
