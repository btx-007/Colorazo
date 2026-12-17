//! Selective Tones · `selective_tones` (BUILD_PLAN §6.54): the shared selective tones of `azo-core` on Oklab L.

use super::controls::{slider, Control};
use super::SIGNED_RANGE;
use serde::{Deserialize, Serialize};

/// Range of all four sliders (−100..100, 0).
pub const TONE_RANGE: super::Range = SIGNED_RANGE;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub highlights: f32,
    pub midtones: f32,
    pub shadows: f32,
    pub blacks: f32,
}

impl Params {
    pub fn clamp(&mut self) {
        for v in [
            &mut self.highlights,
            &mut self.midtones,
            &mut self.shadows,
            &mut self.blacks,
        ] {
            *v = TONE_RANGE.clamp(*v);
        }
    }
    pub fn is_identity(&self) -> bool {
        *self == Self::default()
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("highlights", "Highlights", TONE_RANGE),
    slider("midtones", "Midtones", TONE_RANGE),
    slider("shadows", "Shadows", TONE_RANGE),
    slider("blacks", "Blacks", TONE_RANGE),
];
