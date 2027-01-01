//! Auto Enhance · `auto_enhance` (filter 66; the user's idea, 2027-01-01): one slider that gives a photo what
//! it lacks. What is done follows from measurements of the photo (`filters/auto_enhance.rs`).

use super::controls::{slider, Control};
use super::{pct, signed, Range};
use serde::{Deserialize, Serialize};

/// What kind of photo it is. Skin cannot be told from sand, wood or autumn leaves by its colour, so the user
/// says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoType {
    /// Anything; careful with skin.
    #[default]
    General,
    /// Crisper, richer colours, deeper skies, more haze removal.
    Landscape,
    /// Soft contrast, calm skin, sky and haze mostly left alone.
    Portrait,
}

/// Overall strength, %: 50 = the measured recipe as it is, 100 = twice as much.
pub const STRENGTH_RANGE: Range = pct(50.0);
/// How much of the light, colour and detail parts is used: −100 = none, 0 = as measured, 100 = double.
pub const PART_RANGE: Range = signed(0.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub photo_type: PhotoType,
    pub strength: f32,
    pub light: f32,
    pub color: f32,
    pub detail: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            photo_type: PhotoType::General,
            strength: STRENGTH_RANGE.default,
            light: PART_RANGE.default,
            color: PART_RANGE.default,
            detail: PART_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.light = PART_RANGE.clamp(self.light);
        self.color = PART_RANGE.clamp(self.color);
        self.detail = PART_RANGE.clamp(self.detail);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "photo_type",
        label: "Photo Type",
        options: &[
            ("general", "General"),
            ("landscape", "Landscape"),
            ("portrait", "Portrait"),
        ],
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    Control::Advanced(&[
        slider("light", "Light", PART_RANGE),
        slider("color", "Color", PART_RANGE),
        slider("detail", "Detail", PART_RANGE),
    ]),
];
