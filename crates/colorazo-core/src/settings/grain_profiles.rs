//! Grain Profiles · `grain_profiles` (BUILD_PLAN §6.25): the shared grain profiles of `azo-core` (the
//! black-and-white list and the 8 colour profiles) on Oklab L.

use super::controls::{slider, Control};
use alloc::string::{String, ToString};
pub use azo_core::settings::{FILM_GRAIN_INTENSITY_RANGE, FILM_GRAIN_SIZE_RANGE};
use serde::{Deserialize, Serialize};

/// Profile id meaning "no grain".
pub const ORIGINAL: &str = "original";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// [`ORIGINAL`] or an id of `azo_core::presets::{FILM_GRAIN_PROFILES, COLOR_GRAIN_PROFILES}`.
    pub profile: String,
    /// 0..200 %.
    pub intensity: f32,
    /// 0.25..4 (multiplies the profile's grain size).
    pub grain_size: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            profile: ORIGINAL.to_string(),
            intensity: FILM_GRAIN_INTENSITY_RANGE.default,
            grain_size: FILM_GRAIN_SIZE_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        if azo_core::presets::any_grain_profile(&self.profile).is_none() {
            self.profile = ORIGINAL.to_string();
        }
        self.intensity = FILM_GRAIN_INTENSITY_RANGE.clamp(self.intensity);
        self.grain_size = FILM_GRAIN_SIZE_RANGE.clamp(self.grain_size);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "profile",
        widget: "grain_profile",
    },
    slider("intensity", "Intensity", FILM_GRAIN_INTENSITY_RANGE),
    slider("grain_size", "Grain Size", FILM_GRAIN_SIZE_RANGE),
];
