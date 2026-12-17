//! Colorize · `colorize` (BUILD_PLAN §6.10).

use super::controls::{hue, slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// How the colour is laid over the image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    SoftLight,
    Color,
    Overlay,
    Multiply,
    Screen,
}

pub const HUE_RANGE: Range = hue_range(30.0);
pub const COLOR_SATURATION_RANGE: Range = pct(60.0);
pub const STRENGTH_RANGE: Range = pct(50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub hue: f32,
    pub color_saturation: f32,
    pub strength: f32,
    pub brightness: f32,
    pub contrast: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::SoftLight,
            hue: HUE_RANGE.default,
            color_saturation: COLOR_SATURATION_RANGE.default,
            strength: STRENGTH_RANGE.default,
            brightness: SIGNED_RANGE.default,
            contrast: SIGNED_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.hue = HUE_RANGE.clamp(self.hue);
        self.color_saturation = COLOR_SATURATION_RANGE.clamp(self.color_saturation);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
        self.contrast = SIGNED_RANGE.clamp(self.contrast);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[
            ("soft_light", "Soft Light"),
            ("color", "Color"),
            ("overlay", "Overlay"),
            ("multiply", "Multiply"),
            ("screen", "Screen"),
        ],
    },
    hue("hue", "Hue", HUE_RANGE),
    slider(
        "color_saturation",
        "Color Saturation",
        COLOR_SATURATION_RANGE,
    ),
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
];
