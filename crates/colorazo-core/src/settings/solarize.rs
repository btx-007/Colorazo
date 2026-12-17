//! Solarization · `solarize` (BUILD_PLAN §6.56).

use super::controls::{slider, Control};
use super::{Range, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

pub const THRESHOLD_RANGE: Range = Range::new(0.0, 100.0, 50.0);
pub const STRENGTH_RANGE: Range = Range::new(0.0, 100.0, 60.0);

/// Color = per channel; B&W = on the luma, grey result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    Color,
    Bw,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub threshold: f32,
    pub strength: f32,
    pub saturation: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::Color,
            threshold: THRESHOLD_RANGE.default,
            strength: STRENGTH_RANGE.default,
            saturation: SIGNED_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.threshold = THRESHOLD_RANGE.clamp(self.threshold);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.saturation = SIGNED_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[("color", "Color"), ("bw", "Bw")],
    },
    slider("threshold", "Threshold", THRESHOLD_RANGE),
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("saturation", "Saturation", SIGNED_RANGE),
];
