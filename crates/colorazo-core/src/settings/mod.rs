//! The `Params` struct of every filter: its sliders, their ranges and defaults (the **one** place for them,
//! AGENTS.md rule 5). `Params::default()` is the neutral setting where the filter has one; look 01 (the
//! values a newly added filter gets) is in the filter module (`filters/<id>.rs`).
//!
//! Every struct has `#[serde(default)]`: missing keys take their defaults and unknown keys are ignored.

pub use azo_core::settings::Range;

pub mod bleach_bypass;
pub mod borders;
pub mod bw;
pub mod center_light;
pub mod curves;
pub mod deep_contrast;
pub mod detail_boost;
pub mod film_grain;
pub mod global;
pub mod grain_profiles;
pub mod haze;
pub mod high_key;
pub mod hsl;
pub mod low_key;
pub mod pure_contrast;
pub mod selective_tones;
pub mod smart_contrast;
pub mod solarize;
pub mod texture_contrast;
pub mod vignette;
pub mod white_balance;

/// −100..100 %, default 0: most colour and tone sliders.
pub const SIGNED_RANGE: Range = Range::new(-100.0, 100.0, 0.0);
/// Hue rotation in degrees.
pub const HUE_ROTATE_RANGE: Range = Range::new(-180.0, 180.0, 0.0);
/// Radius of the colour picker, pixels on screen.
pub const PICKER_RADIUS_RANGE: Range = Range::new(1.0, 50.0, 5.0);
