//! White Balance · `white_balance` (BUILD_PLAN §6.62).

use super::controls::{slider, Control};
use super::{PICKER_RADIUS_RANGE, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// Linear RGB of the sampled area (`None` = nothing picked).
    pub picked: Option<[f32; 3]>,
    /// Pipette radius, screen pixels (UI).
    pub picker_radius: f32,
    /// −100 (cooler) .. 100 (warmer).
    pub temperature: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            picked: None,
            picker_radius: PICKER_RADIUS_RANGE.default,
            temperature: SIGNED_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        if let Some(c) = &mut self.picked {
            if c.iter().any(|v| !v.is_finite()) {
                self.picked = None;
            } else {
                *c = c.map(|v| v.clamp(0.0, 1.0));
            }
        }
        self.picker_radius = PICKER_RADIUS_RANGE.clamp(self.picker_radius);
        self.temperature = SIGNED_RANGE.clamp(self.temperature);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "picked",
        widget: "picker",
    },
    slider("picker_radius", "Picker Radius", PICKER_RADIUS_RANGE),
    slider("temperature", "Temperature", SIGNED_RANGE),
];
