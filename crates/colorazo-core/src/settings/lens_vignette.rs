//! Lens Vignette · `lens_vignette` (BUILD_PLAN §6.61).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Darkens (−) or brightens (+) the edges, %.
pub const AMOUNT_RANGE: Range = signed(-40.0);
pub const SIZE_RANGE: Range = pct(50.0);
pub const SHAPE_RANGE: Range = PCT_RANGE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub amount: f32,
    pub size: f32,
    pub shape: f32,
    /// Centre as fractions of width / height.
    pub center: [f32; 2],
}

impl Default for Params {
    fn default() -> Self {
        Self {
            amount: AMOUNT_RANGE.default,
            size: SIZE_RANGE.default,
            shape: SHAPE_RANGE.default,
            center: [0.5, 0.5],
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.amount = AMOUNT_RANGE.clamp(self.amount);
        self.size = SIZE_RANGE.clamp(self.size);
        self.shape = SHAPE_RANGE.clamp(self.shape);
        self.center = self.center.map(|v| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.5
            }
        });
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("amount", "Amount", AMOUNT_RANGE),
    slider("size", "Size", SIZE_RANGE),
    slider("shape", "Shape", SHAPE_RANGE),
    Control::Point {
        key: "center",
        label: "Center",
    },
];
