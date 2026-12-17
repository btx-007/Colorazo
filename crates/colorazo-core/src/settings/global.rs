//! Global Adjustments · `global` (BUILD_PLAN §6.29).

use super::controls::{hue, slider, Control};
use super::{HUE_ROTATE_RANGE, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

/// Every slider (−100..100, 0) except `hue` ([`HUE_ROTATE_RANGE`], degrees).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub structure: f32,
    pub shadow: f32,
    pub warmth: f32,
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub hue: f32,
}

impl Params {
    pub fn clamp(&mut self) {
        for v in [
            &mut self.brightness,
            &mut self.contrast,
            &mut self.saturation,
            &mut self.structure,
            &mut self.shadow,
            &mut self.warmth,
            &mut self.red,
            &mut self.green,
            &mut self.blue,
        ] {
            *v = SIGNED_RANGE.clamp(*v);
        }
        self.hue = HUE_ROTATE_RANGE.clamp(self.hue);
    }
    pub fn is_identity(&self) -> bool {
        *self == Self::default()
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
    slider("saturation", "Saturation", SIGNED_RANGE),
    slider("structure", "Structure", SIGNED_RANGE),
    slider("shadow", "Shadow", SIGNED_RANGE),
    slider("warmth", "Warmth", SIGNED_RANGE),
    slider("red", "Red", SIGNED_RANGE),
    slider("green", "Green", SIGNED_RANGE),
    slider("blue", "Blue", SIGNED_RANGE),
    hue("hue", "Hue", HUE_ROTATE_RANGE),
];
