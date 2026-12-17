//! Haze Removal · `haze` (BUILD_PLAN §6.7): the shared dark-channel haze removal of `azo-core`.

use super::controls::{slider, Control};
use serde::{Deserialize, Serialize};

/// Intensity, % (slider default 0; look 01 sets 70).
pub const INTENSITY_RANGE: super::Range = super::Range::new(0.0, 100.0, 0.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub intensity: f32,
}

impl Params {
    pub fn clamp(&mut self) {
        self.intensity = INTENSITY_RANGE.clamp(self.intensity);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[slider("intensity", "Intensity", INTENSITY_RANGE)];
