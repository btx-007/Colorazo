//! Smart Contrast · `smart_contrast` (BUILD_PLAN §6.51).

use super::controls::{slider, Control};
use super::Range;
use serde::{Deserialize, Serialize};

/// Removes the average colour cast of the midtones, %.
pub const CAST_RANGE: Range = Range::new(0.0, 100.0, 0.0);
/// Stretches the tones to the full range, %.
pub const CONTRAST_RANGE: Range = Range::new(0.0, 100.0, 0.0);
/// Local detail contrast, %.
pub const DYNAMIC_RANGE: Range = Range::new(0.0, 100.0, 0.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub cast: f32,
    pub contrast: f32,
    pub dynamic: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            cast: CAST_RANGE.default,
            contrast: CONTRAST_RANGE.default,
            dynamic: DYNAMIC_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.cast = CAST_RANGE.clamp(self.cast);
        self.contrast = CONTRAST_RANGE.clamp(self.contrast);
        self.dynamic = DYNAMIC_RANGE.clamp(self.dynamic);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("cast", "Cast", CAST_RANGE),
    slider("contrast", "Contrast", CONTRAST_RANGE),
    slider("dynamic", "Dynamic", DYNAMIC_RANGE),
];
