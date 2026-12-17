//! Vignette · `vignette` (BUILD_PLAN §6.59): the shared vignette of `azo-core`, as a luminance multiplier
//! in linear light.

use super::controls::{slider, Control};
pub use azo_core::settings::{
    VIGNETTE_AMOUNT_RANGE, VIGNETTE_CENTER_RANGE, VIGNETTE_SHAPE_RANGE, VIGNETTE_SIZE_RANGE,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// −100 (darken) .. 100 (lighten).
    pub amount: f32,
    /// 0 = round … 100 = rectangular.
    pub shape: f32,
    pub size: f32,
    /// (x, y) as fractions of width / height.
    pub center: [f32; 2],
}

impl Default for Params {
    fn default() -> Self {
        Self {
            amount: VIGNETTE_AMOUNT_RANGE.default,
            shape: VIGNETTE_SHAPE_RANGE.default,
            size: VIGNETTE_SIZE_RANGE.default,
            center: [VIGNETTE_CENTER_RANGE.default; 2],
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.amount = VIGNETTE_AMOUNT_RANGE.clamp(self.amount);
        self.shape = VIGNETTE_SHAPE_RANGE.clamp(self.shape);
        self.size = VIGNETTE_SIZE_RANGE.clamp(self.size);
        self.center = self.center.map(|v| VIGNETTE_CENTER_RANGE.clamp(v));
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("amount", "Amount", VIGNETTE_AMOUNT_RANGE),
    slider("shape", "Shape", VIGNETTE_SHAPE_RANGE),
    slider("size", "Size", VIGNETTE_SIZE_RANGE),
    Control::Point {
        key: "center",
        label: "Center",
    },
];
