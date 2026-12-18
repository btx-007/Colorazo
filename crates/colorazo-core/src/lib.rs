//! # colorazo-core
//!
//! The Colorazo image engine (BUILD_PLAN §3–§7). Everything that touches pixels lives here or in the shared
//! `azo-core` crate; the app, the CLI and the WASM plug-in only call into it.
//!
//! * [`space`]: the working space E (sRGB-encoded RGB), Oklab / HSV helpers, `fit`, `warm`, tone weights.
//! * [`blend`]: the 14 blending modes.
//! * [`stack`]: [`Settings`] = the filter stack (at most 15 [`FilterInstance`]s), JSON load / save, clamp.
//! * [`registry`]: [`FilterKind`] ⇄ [`FilterInfo`] ⇄ [`FilterParams`] ⇄ the filter's `apply`.
//! * [`settings`]: the `Params` struct (ranges and defaults) of every filter.
//! * [`filters`]: one module per filter (algorithm, looks, tests).
//! * [`render`]: runs the stack (blend, mix, opacity field), tiles, proxy renders.
//! * [`stats`], [`cache`]: whole-image measurements and the per-filter preview cache.
//! * [`presets`]: the built-in presets (whole stacks).
//!
//! Builds as `no_std + alloc` with `--no-default-features` (the WASM plug-in).

#![cfg_attr(not(any(feature = "std", feature = "std-math")), no_std)]

extern crate alloc;

pub mod blend;
pub mod cache;
pub mod filters;
pub mod lite;
pub mod presets;
pub mod registry;
pub mod render;
pub mod settings;
pub mod space;
pub mod stack;
pub mod stats;

pub use azo_core::image::{GrayF32, ImageF32, Region};
pub use blend::BlendMode;
pub use registry::{FilterInfo, FilterKind, FilterParams};
pub use render::{render, render_region, render_via_proxy, RenderCtx};
pub use space::ImageE;
pub use stack::{FilterInstance, Settings, MAX_FILTERS};
