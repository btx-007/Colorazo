//! What the GUI shows for each filter: a list of [`Control`]s per `Params` struct (`CONTROLS` in every
//! settings module). The app draws them generically and edits the setting through its JSON key, so the
//! ranges stay in one place (AGENTS.md rule 5) and a new filter needs no GUI code unless it has a special
//! widget ([`Control::Custom`]).
//!
//! Keys are the JSON keys of the `Params` struct (flattened structs put their keys at the top level).

use super::Range;

/// One control of a filter section, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    /// A number slider (double-click resets to `range.default`).
    Slider {
        key: &'static str,
        label: &'static str,
        range: Range,
        /// Drawn over a hue rainbow (hue sliders).
        hue: bool,
    },
    /// An on/off switch.
    Switch {
        key: &'static str,
        label: &'static str,
    },
    /// A menu of named values. `options` are (JSON value, label).
    Choice {
        key: &'static str,
        label: &'static str,
        options: &'static [(&'static str, &'static str)],
    },
    /// A point on the image (`[x, y]`, fractions of width and height), placed with an on-image tool.
    Point {
        key: &'static str,
        label: &'static str,
    },
    /// Sliders that the guide puts under an "Advanced" fold.
    Advanced(&'static [Control]),
    /// A special widget the app draws itself (Color Grading wheel, HSL tiles, curves, pickers, …), named by
    /// the key it edits.
    Custom {
        key: &'static str,
        widget: &'static str,
    },
}

impl Control {
    /// The JSON key the control edits (`None` for an Advanced group).
    pub fn key(&self) -> Option<&'static str> {
        match self {
            Control::Slider { key, .. }
            | Control::Switch { key, .. }
            | Control::Choice { key, .. }
            | Control::Point { key, .. }
            | Control::Custom { key, .. } => Some(key),
            Control::Advanced(_) => None,
        }
    }

    /// Every key of this control, including those inside an Advanced group.
    pub fn keys(&self) -> alloc::vec::Vec<&'static str> {
        match self {
            Control::Advanced(cs) => cs.iter().flat_map(|c| c.keys()).collect(),
            c => c.key().into_iter().collect(),
        }
    }
}

/// A slider.
pub const fn slider(key: &'static str, label: &'static str, range: Range) -> Control {
    Control::Slider {
        key,
        label,
        range,
        hue: false,
    }
}

/// A hue slider.
pub const fn hue(key: &'static str, label: &'static str, range: Range) -> Control {
    Control::Slider {
        key,
        label,
        range,
        hue: true,
    }
}

/// The three gradient sliders of [`super::GradientParams`] (flattened into the filter's keys).
pub const GRADIENT: [Control; 3] = [
    slider("blend", "Blend", super::BLEND_RANGE),
    slider("shift", "Vertical Shift", super::SIGNED_RANGE),
    slider("rotation", "Rotation", super::ROTATION_RANGE),
];
