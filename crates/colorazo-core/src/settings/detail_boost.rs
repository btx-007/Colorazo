//! Detail Boost · `detail_boost` (BUILD_PLAN §6.17).

use super::controls::{slider, Control};
use super::{Range, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

pub const DETAIL_RANGE: Range = Range::new(0.0, 100.0, 40.0);

/// Size of the details that are boosted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Radius {
    Small,
    #[default]
    Normal,
    Large,
}

impl Radius {
    /// Radius of the edge-preserving base layer, % of the short side.
    pub fn percent(self) -> f32 {
        match self {
            Radius::Small => 1.0,
            Radius::Normal => 3.0,
            Radius::Large => 6.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub detail: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub radius: Radius,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            detail: DETAIL_RANGE.default,
            contrast: SIGNED_RANGE.default,
            saturation: SIGNED_RANGE.default,
            radius: Radius::Normal,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.detail = DETAIL_RANGE.clamp(self.detail);
        self.contrast = SIGNED_RANGE.clamp(self.contrast);
        self.saturation = SIGNED_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("detail", "Detail", DETAIL_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
    slider("saturation", "Saturation", SIGNED_RANGE),
    Control::Choice {
        key: "radius",
        label: "Radius",
        options: &[("small", "Small"), ("normal", "Normal"), ("large", "Large")],
    },
];
