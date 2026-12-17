//! Remove Color Cast · `remove_cast` (BUILD_PLAN §6.53).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Measured on the whole image (needs statistics; not in the plug-in).
    #[default]
    Auto,
    /// The colour picked with the pipette.
    Picked,
}

pub const STRENGTH_RANGE: Range = pct(100.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub mode: Mode,
    /// Oklab (a, b) of the picked colour, `None` = nothing picked.
    pub picked: Option<[f32; 2]>,
    /// Pipette radius, screen pixels (UI).
    pub picker_radius: f32,
    pub strength: f32,
    pub brightness: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            mode: Mode::Auto,
            picked: None,
            picker_radius: PICKER_RADIUS_RANGE.default,
            strength: STRENGTH_RANGE.default,
            brightness: SIGNED_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        if let Some(c) = &mut self.picked {
            if c.iter().any(|v| !v.is_finite()) {
                self.picked = None;
            } else {
                *c = c.map(|v| v.clamp(-0.5, 0.5));
            }
        }
        self.picker_radius = PICKER_RADIUS_RANGE.clamp(self.picker_radius);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "mode",
        label: "Mode",
        options: &[("auto", "Auto"), ("picked", "Picked")],
    },
    Control::Custom {
        key: "picked",
        widget: "picker",
    },
    slider("picker_radius", "Picker Radius", PICKER_RADIUS_RANGE),
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
];
