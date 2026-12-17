//! Night Look · `night` (BUILD_PLAN §6.43).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NightColor {
    Neutral,
    #[default]
    Blue,
    Green,
    Violet,
    Amber,
}

impl NightColor {
    /// Tint hue, `None` = no tint.
    pub fn hue(self) -> Option<f32> {
        match self {
            NightColor::Neutral => None,
            NightColor::Blue => Some(220.0),
            NightColor::Green => Some(140.0),
            NightColor::Violet => Some(275.0),
            NightColor::Amber => Some(40.0),
        }
    }
}

pub const BLUR_RANGE: Range = pct(30.0);
pub const CONTRAST_RANGE: Range = pct(40.0);
pub const BRIGHTNESS_RANGE: Range = signed(-40.0);
pub const COLOR_STRENGTH_RANGE: Range = pct(60.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub blur: f32,
    pub contrast: f32,
    pub brightness: f32,
    pub color: NightColor,
    pub color_strength: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            blur: BLUR_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            brightness: BRIGHTNESS_RANGE.default,
            color: NightColor::Blue,
            color_strength: COLOR_STRENGTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.blur = BLUR_RANGE.clamp(self.blur);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.brightness = BRIGHTNESS_RANGE.clamp(self.brightness);
        self.color_strength = COLOR_STRENGTH_RANGE.clamp(self.color_strength);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("blur", "Blur", BLUR_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("brightness", "Brightness", BRIGHTNESS_RANGE),
    Control::Choice {
        key: "color",
        label: "Color",
        options: &[
            ("neutral", "Neutral"),
            ("blue", "Blue"),
            ("green", "Green"),
            ("violet", "Violet"),
            ("amber", "Amber"),
        ],
    },
    slider("color_strength", "Color Strength", COLOR_STRENGTH_RANGE),
];
