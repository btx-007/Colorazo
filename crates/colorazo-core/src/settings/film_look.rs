//! The Film Looks (BUILD_PLAN §6.20–6.23): one shared model, one `Params` type per family (they differ only in
//! their default film). Choosing a film loads its [`FilmDetails`]; editing a detail makes a custom film.

use super::controls::{hue, slider, Control};
use super::*;
use crate::presets::films::Film;
use serde::{Deserialize, Serialize};

pub const GAMMA_RANGE: Range = Range::new(0.5, 2.0, 1.0);
pub const LIFT_RANGE: Range = Range::new(0.0, 0.3, 0.0);
pub const TINT_RANGE: Range = PCT_RANGE;
pub const FADE_RANGE: Range = PCT_RANGE;
pub const GRAIN_RANGE: Range = PCT_RANGE;
/// Grain size (σ of the grain, ×0.7 full-resolution pixels).
pub const GRAIN_SIZE_RANGE: Range = Range::new(0.5, 3.0, 1.0);
pub const VIGNETTE_RANGE: Range = Range::new(-100.0, 0.0, 0.0);
pub const STRENGTH_RANGE: Range = pct(100.0);

/// The "Film details" (advanced, collapsed in the UI).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilmDetails {
    pub gamma_r: f32,
    pub gamma_g: f32,
    pub gamma_b: f32,
    pub lift: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub shadow_hue: f32,
    pub shadow_tint: f32,
    pub highlight_hue: f32,
    pub highlight_tint: f32,
    pub fade: f32,
    pub grain: f32,
    pub grain_size: f32,
    pub vignette: f32,
}

impl Default for FilmDetails {
    /// A neutral film (changes nothing).
    fn default() -> Self {
        Self {
            gamma_r: 1.0,
            gamma_g: 1.0,
            gamma_b: 1.0,
            lift: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            shadow_hue: 0.0,
            shadow_tint: 0.0,
            highlight_hue: 0.0,
            highlight_tint: 0.0,
            fade: 0.0,
            grain: 0.0,
            grain_size: GRAIN_SIZE_RANGE.default,
            vignette: 0.0,
        }
    }
}

impl FilmDetails {
    /// The details of a film of the table.
    pub fn of(f: &Film) -> Self {
        Self {
            gamma_r: f.gamma[0],
            gamma_g: f.gamma[1],
            gamma_b: f.gamma[2],
            lift: f.lift,
            contrast: f.contrast,
            saturation: f.saturation,
            shadow_hue: f.shadow.0,
            shadow_tint: f.shadow.1,
            highlight_hue: f.highlight.0,
            highlight_tint: f.highlight.1,
            fade: f.fade,
            grain: f.grain,
            grain_size: GRAIN_SIZE_RANGE.default,
            vignette: f.vignette,
        }
    }

    pub fn clamp(&mut self) {
        for g in [&mut self.gamma_r, &mut self.gamma_g, &mut self.gamma_b] {
            *g = GAMMA_RANGE.clamp(*g);
        }
        self.lift = LIFT_RANGE.clamp(self.lift);
        self.contrast = SIGNED_RANGE.clamp(self.contrast);
        self.saturation = SIGNED_RANGE.clamp(self.saturation);
        self.shadow_hue = hue_range(0.0).clamp(self.shadow_hue);
        self.shadow_tint = TINT_RANGE.clamp(self.shadow_tint);
        self.highlight_hue = hue_range(0.0).clamp(self.highlight_hue);
        self.highlight_tint = TINT_RANGE.clamp(self.highlight_tint);
        self.fade = FADE_RANGE.clamp(self.fade);
        self.grain = GRAIN_RANGE.clamp(self.grain);
        self.grain_size = GRAIN_SIZE_RANGE.clamp(self.grain_size);
        self.vignette = VIGNETTE_RANGE.clamp(self.vignette);
    }
}

/// The film details of the GUI (folded under "Film details").
pub const DETAIL_CONTROLS: &[Control] = &[
    slider("gamma_r", "Red Gamma", GAMMA_RANGE),
    slider("gamma_g", "Green Gamma", GAMMA_RANGE),
    slider("gamma_b", "Blue Gamma", GAMMA_RANGE),
    slider("lift", "Lift", LIFT_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
    slider("saturation", "Saturation", SIGNED_RANGE),
    hue("shadow_hue", "Shadow Hue", hue_range(0.0)),
    slider("shadow_tint", "Shadow Tint", TINT_RANGE),
    hue("highlight_hue", "Highlight Hue", hue_range(0.0)),
    slider("highlight_tint", "Highlight Tint", TINT_RANGE),
    slider("fade", "Fade", FADE_RANGE),
    slider("grain", "Grain", GRAIN_RANGE),
    slider("grain_size", "Grain Size", GRAIN_SIZE_RANGE),
    slider("vignette", "Vignette", VIGNETTE_RANGE),
];

/// What the GUI shows for every film family (`settings::controls`). The film menu lists the family's
/// table (`presets::films`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "film",
        widget: "film",
    },
    slider("strength", "Strength", STRENGTH_RANGE),
    Control::Advanced(DETAIL_CONTROLS),
];

/// Defines the `Params` of one film family (`$table`: its film list; the first film is the default).
macro_rules! film_family {
    ($table:expr) => {
        use crate::presets::films::Film;
        pub use crate::settings::film_look::CONTROLS;
        use crate::settings::film_look::{FilmDetails, STRENGTH_RANGE};
        use alloc::string::{String, ToString};
        use serde::{Deserialize, Serialize};

        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Params {
            /// The film the details were loaded from (a label; the details decide the look).
            pub film: String,
            pub strength: f32,
            #[serde(flatten)]
            pub details: FilmDetails,
        }

        impl Default for Params {
            fn default() -> Self {
                Self::of(&$table[0])
            }
        }

        impl Params {
            /// A film of the table at full strength.
            pub fn of(f: &Film) -> Self {
                Self {
                    film: f.name.to_string(),
                    strength: STRENGTH_RANGE.default,
                    details: FilmDetails::of(f),
                }
            }

            pub fn clamp(&mut self) {
                self.strength = STRENGTH_RANGE.clamp(self.strength);
                self.details.clamp();
            }
        }
    };
}
pub(crate) use film_family;
