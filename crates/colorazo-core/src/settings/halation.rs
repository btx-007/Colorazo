//! Halation · `halation` (BUILD_PLAN §6.34). All sliders default to 0 (off); look 01 Classic is what a newly
//! added filter gets (guide p.303).

use super::controls::{hue, slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

pub const HUE_RANGE: Range = hue_range(10.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub intensity: f32,
    pub spread: f32,
    pub sensitivity: f32,
    /// Advanced: softens the edge of the halo.
    pub blur: f32,
    /// Advanced: brightness of the halo.
    pub glow: f32,
    pub colorization: bool,
    pub hue: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            intensity: 0.0,
            spread: 0.0,
            sensitivity: 0.0,
            blur: 0.0,
            glow: 0.0,
            colorization: false,
            hue: HUE_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        for v in [
            &mut self.intensity,
            &mut self.spread,
            &mut self.sensitivity,
            &mut self.blur,
            &mut self.glow,
        ] {
            *v = PCT_RANGE.clamp(*v);
        }
        self.hue = HUE_RANGE.clamp(self.hue);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("intensity", "Intensity", PCT_RANGE),
    slider("spread", "Spread", PCT_RANGE),
    slider("sensitivity", "Sensitivity", PCT_RANGE),
    Control::Advanced(&[
        slider("blur", "Blur", PCT_RANGE),
        slider("glow", "Glow", PCT_RANGE),
    ]),
    Control::Switch {
        key: "colorization",
        label: "Colorization",
    },
    hue("hue", "Hue", HUE_RANGE),
];
