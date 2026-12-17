//! Texture Contrast · `texture_contrast` (BUILD_PLAN §6.58).

use super::controls::{slider, Control};
use super::{Range, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

/// Highlights, midtones, shadows: 0..100 %, default 30.
pub const BAND_RANGE: Range = Range::new(0.0, 100.0, 30.0);

/// Detail size and strength.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Standard,
    Strong,
    Fine,
    Soft,
}

impl Kind {
    /// Blur σ (% of the short side) and gain.
    pub fn sigma_gain(self) -> (f32, f32) {
        match self {
            Kind::Standard => (1.5, 1.0),
            Kind::Strong => (1.5, 2.0),
            Kind::Fine => (0.5, 1.0),
            Kind::Soft => (3.0, 0.6),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub highlights: f32,
    pub midtones: f32,
    pub shadows: f32,
    pub saturation: f32,
    /// "type" in the guide (a Rust keyword).
    #[serde(rename = "type")]
    pub kind: Kind,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            highlights: BAND_RANGE.default,
            midtones: BAND_RANGE.default,
            shadows: BAND_RANGE.default,
            saturation: SIGNED_RANGE.default,
            kind: Kind::Standard,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.highlights = BAND_RANGE.clamp(self.highlights);
        self.midtones = BAND_RANGE.clamp(self.midtones);
        self.shadows = BAND_RANGE.clamp(self.shadows);
        self.saturation = SIGNED_RANGE.clamp(self.saturation);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("highlights", "Highlights", BAND_RANGE),
    slider("midtones", "Midtones", BAND_RANGE),
    slider("shadows", "Shadows", BAND_RANGE),
    slider("saturation", "Saturation", SIGNED_RANGE),
    Control::Choice {
        key: "type",
        label: "Type",
        options: &[
            ("standard", "Standard"),
            ("strong", "Strong"),
            ("fine", "Fine"),
            ("soft", "Soft"),
        ],
    },
];
