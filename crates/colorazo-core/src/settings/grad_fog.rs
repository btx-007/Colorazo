//! Graduated Fog · `grad_fog` (BUILD_PLAN §6.31).

use super::controls::{slider, Control, GRADIENT};
use super::*;
use serde::{Deserialize, Serialize};

pub const FOG_RANGE: Range = pct(50.0);
pub const BLUR_RANGE: Range = pct(50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub fog: f32,
    pub blur: f32,
    #[serde(flatten)]
    pub gradient: GradientParams,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            fog: FOG_RANGE.default,
            blur: BLUR_RANGE.default,
            gradient: GradientParams::default(),
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.fog = FOG_RANGE.clamp(self.fog);
        self.blur = BLUR_RANGE.clamp(self.blur);
        self.gradient.clamp();
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("fog", "Fog", FOG_RANGE),
    slider("blur", "Blur", BLUR_RANGE),
    GRADIENT[0],
    GRADIENT[1],
    GRADIENT[2],
];
