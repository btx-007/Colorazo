//! Fog · `fog` (BUILD_PLAN §6.26).

use super::controls::{hue, slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Fog amount, %.
pub const FOG_RANGE: Range = pct(40.0);
/// Blur behind the fog, %.
pub const BLUR_RANGE: Range = pct(50.0);
/// Fog brightness, %.
pub const FOG_BRIGHTNESS_RANGE: Range = pct(85.0);
/// Fog hue, degrees.
pub const FOG_HUE_RANGE: Range = hue_range(0.0);
/// Fog tint, %.
pub const FOG_TINT_RANGE: Range = PCT_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub fog: f32,
    pub blur: f32,
    pub fog_brightness: f32,
    pub fog_hue: f32,
    pub fog_tint: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            fog: FOG_RANGE.default,
            blur: BLUR_RANGE.default,
            fog_brightness: FOG_BRIGHTNESS_RANGE.default,
            fog_hue: FOG_HUE_RANGE.default,
            fog_tint: FOG_TINT_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.fog = FOG_RANGE.clamp(self.fog);
        self.blur = BLUR_RANGE.clamp(self.blur);
        self.fog_brightness = FOG_BRIGHTNESS_RANGE.clamp(self.fog_brightness);
        self.fog_hue = FOG_HUE_RANGE.clamp(self.fog_hue);
        self.fog_tint = FOG_TINT_RANGE.clamp(self.fog_tint);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("fog", "Fog", FOG_RANGE),
    slider("blur", "Blur", BLUR_RANGE),
    slider("fog_brightness", "Fog Brightness", FOG_BRIGHTNESS_RANGE),
    hue("fog_hue", "Fog Hue", FOG_HUE_RANGE),
    slider("fog_tint", "Fog Tint", FOG_TINT_RANGE),
];
