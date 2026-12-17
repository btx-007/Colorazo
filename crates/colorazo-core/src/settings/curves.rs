//! Levels & Curves · `curves` (BUILD_PLAN §6.41): the shared levels and curves of `azo-core`.

use super::controls::Control;
use azo_core::settings::repair_curve;
pub use azo_core::settings::{
    curve_is_identity, identity_curve, CurveChannel, Curves, Levels, LEVELS_HIGHLIGHTS_RANGE,
    LEVELS_MIDTONES_RANGE, LEVELS_SHADOWS_RANGE,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub levels: Levels,
    /// `rgb` = the master curve (all three channels), `red` / `green` / `blue` one channel each;
    /// `channel` = which one the widget edits (UI only).
    pub curves: Curves,
}

impl Params {
    pub fn clamp(&mut self) {
        let l = &mut self.levels;
        l.shadows = LEVELS_SHADOWS_RANGE.clamp(l.shadows);
        l.midtones = LEVELS_MIDTONES_RANGE.clamp(l.midtones);
        l.highlights = LEVELS_HIGHLIGHTS_RANGE.clamp(l.highlights);
        let c = &mut self.curves;
        for curve in [&mut c.rgb, &mut c.red, &mut c.green, &mut c.blue] {
            repair_curve(curve);
        }
    }

    /// True when the filter changes nothing.
    pub fn is_identity(&self) -> bool {
        let c = &self.curves;
        self.levels.is_identity()
            && curve_is_identity(&c.rgb)
            && curve_is_identity(&c.red)
            && curve_is_identity(&c.green)
            && curve_is_identity(&c.blue)
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "levels",
        widget: "levels",
    },
    Control::Custom {
        key: "curves",
        widget: "curves",
    },
];
