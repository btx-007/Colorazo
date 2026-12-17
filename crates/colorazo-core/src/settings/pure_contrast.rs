//! Pure Contrast · `pure_contrast` (BUILD_PLAN §6.12).

use super::controls::{slider, Control};
use super::{Range, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

pub const CONTRAST_RANGE: Range = Range::new(-100.0, 100.0, 30.0);

/// Standard = the tone curve; Dynamic = local contrast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    Standard,
    Dynamic,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub method: Method,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            brightness: SIGNED_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            saturation: SIGNED_RANGE.default,
            method: Method::Standard,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.saturation = SIGNED_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("saturation", "Saturation", SIGNED_RANGE),
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[("standard", "Standard"), ("dynamic", "Dynamic")],
    },
];
