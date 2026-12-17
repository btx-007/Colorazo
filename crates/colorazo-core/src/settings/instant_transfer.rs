//! Instant Transfer · `instant_transfer` (BUILD_PLAN §6.50).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

pub const COLOR_SHIFT_RANGE: Range = pct(50.0);
pub const FADE_RANGE: Range = pct(40.0);
pub const SATURATION_RANGE: Range = signed(-40.0);
pub const CONTRAST_RANGE: Range = signed(-20.0);
pub const TEXTURE_RANGE: Range = pct(30.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub color_shift: f32,
    pub fade: f32,
    pub saturation: f32,
    pub contrast: f32,
    pub texture: f32,
    pub border: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            color_shift: COLOR_SHIFT_RANGE.default,
            fade: FADE_RANGE.default,
            saturation: SATURATION_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            texture: TEXTURE_RANGE.default,
            border: true,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.color_shift = COLOR_SHIFT_RANGE.clamp(self.color_shift);
        self.fade = FADE_RANGE.clamp(self.fade);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.texture = TEXTURE_RANGE.clamp(self.texture);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("color_shift", "Color Shift", COLOR_SHIFT_RANGE),
    slider("fade", "Fade", FADE_RANGE),
    slider("saturation", "Saturation", SATURATION_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("texture", "Texture", TEXTURE_RANGE),
    Control::Switch {
        key: "border",
        label: "Border",
    },
];
