//! The settings model (BUILD_PLAN §4): a stack of at most 15 filters, applied top to bottom.
//!
//! JSON format:
//! ```json
//! { "format": "colorazo-settings", "version": 1,
//!   "stack": [ { "uid": 1, "kind": "global", "enabled": true, "look": 2, "blend": "normal",
//!                "mix": 100, "opacity": 100, "params": { "contrast": 25, ... }, "locals": [], "collapsed": false } ] }
//! ```
//! Missing keys take their defaults and unknown keys are ignored, so old files keep loading. A filter whose
//! `kind` this version does not know is dropped ([`Settings::from_json`] reports it).

use crate::blend::BlendMode;
use crate::registry::{FilterKind, FilterParams};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use azo_core::settings::{LocalValueSet, Range, OPACITY_RANGE};
use serde::{Deserialize, Serialize};

/// At most this many filters in a stack (p.270).
pub const MAX_FILTERS: usize = 15;
/// `"format"` of a settings file.
pub const FORMAT: &str = "colorazo-settings";
pub const VERSION: u32 = 1;

/// The number next to the blend menu, %.
pub const MIX_RANGE: Range = Range::new(0.0, 100.0, 100.0);
/// The Opacity slider at the bottom of a filter section, %.
pub const FILTER_OPACITY_RANGE: Range = Range::new(0.0, 100.0, 100.0);

/// The slider of a local adjustment (BUILD_PLAN §7.2): only **Op**, the filter's opacity there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalValues {
    /// Filter opacity at this adjustment, % (neutral variant: 0).
    pub opacity: f32,
}

impl Default for LocalValues {
    fn default() -> Self {
        Self {
            opacity: OPACITY_RANGE.default,
        }
    }
}

impl LocalValueSet for LocalValues {
    fn clamp_values(&mut self) {
        self.opacity = OPACITY_RANGE.clamp(self.opacity);
    }
}

/// One local adjustment of a filter. Its own `opacity` field (the mask's strength) stays 100: Colorazo's
/// Op slider is [`LocalValues::opacity`].
pub type LocalAdj = azo_core::settings::LocalAdj<LocalValues>;

/// One filter in the stack.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterInstance {
    /// Stable id inside these settings (history, local adjustments, the preview cache).
    pub uid: u32,
    /// The header switch.
    pub enabled: bool,
    /// Look last chosen from the look menu, numbered from 1 (display only; `params` hold the values).
    pub look: Option<u8>,
    pub blend: BlendMode,
    /// 0..100 %.
    pub mix: f32,
    /// 0..100 %.
    pub opacity: f32,
    pub params: FilterParams,
    pub locals: Vec<LocalAdj>,
    /// Master checkbox of the local adjustments: off = the filter ignores them (they are kept).
    pub locals_enabled: bool,
    /// UI only: the section is folded. Not part of history equality or the preview hash.
    pub collapsed: bool,
}

impl FilterInstance {
    /// A new instance with neutral defaults for blend, mix and opacity.
    pub fn new(uid: u32, params: FilterParams) -> Self {
        Self {
            uid,
            enabled: true,
            look: None,
            blend: BlendMode::Normal,
            mix: MIX_RANGE.default,
            opacity: FILTER_OPACITY_RANGE.default,
            params,
            locals: Vec::new(),
            locals_enabled: true,
            collapsed: false,
        }
    }

    pub fn kind(&self) -> FilterKind {
        self.params.kind()
    }

    pub fn clamp(&mut self) {
        self.mix = MIX_RANGE.clamp(self.mix);
        self.opacity = FILTER_OPACITY_RANGE.clamp(self.opacity);
        if !self.kind().info().blend_allowed {
            self.blend = BlendMode::Normal;
        }
        if let Some(n) = self.look {
            if n == 0 || n as usize > self.kind().info().looks.len() {
                self.look = None;
            }
        }
        self.params.clamp();
        for l in &mut self.locals {
            l.clamp();
        }
    }

    /// Enabled local adjustments (none while the master checkbox is off).
    pub fn active_locals(&self) -> impl Iterator<Item = &LocalAdj> {
        self.locals
            .iter()
            .filter(|l| l.enabled && self.locals_enabled)
    }

    /// Bytes that identify what this filter does (for [`crate::stats::prefix_keys`]): the JSON without
    /// the UI-only `look` and `collapsed`.
    pub fn hash_bytes(&self) -> Vec<u8> {
        let mut raw = RawInstance::from(self);
        raw.look = None;
        raw.collapsed = false;
        serde_json::to_vec(&raw).unwrap_or_default()
    }

    /// Header reset (§4): the default look's values, default blend / mix / opacity; local adjustments are
    /// deleted unless `keep_locals` (Alt+click).
    pub fn reset(&mut self, keep_locals: bool) {
        let k = self.kind();
        self.params = k.look(0).unwrap_or_else(|| k.default_params());
        self.look = Some(1);
        self.blend = BlendMode::Normal;
        self.mix = MIX_RANGE.default;
        self.opacity = FILTER_OPACITY_RANGE.default;
        if !keep_locals {
            self.locals.clear();
        }
    }
}

/// The stack is full (the 16th filter is refused, p.270).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackFull;

impl core::fmt::Display for StackFull {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "At most {MAX_FILTERS} filters. Remove one first.")
    }
}

/// Everything that describes an edit. `Settings::default()` = preset 000 Neutral = empty stack.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub stack: Vec<FilterInstance>,
}

impl Settings {
    /// A uid not used yet.
    pub fn next_uid(&self) -> u32 {
        self.stack.iter().map(|f| f.uid).max().unwrap_or(0) + 1
    }

    /// Adds `kind` at the bottom with its default look (look 01). Returns the new uid.
    pub fn add(&mut self, kind: FilterKind) -> Result<u32, StackFull> {
        self.add_look(kind, 0)
    }

    /// Adds `kind` at the bottom with look `n` (0-based; past the end = the default look).
    pub fn add_look(&mut self, kind: FilterKind, n: usize) -> Result<u32, StackFull> {
        let (params, n) = match kind.look(n) {
            Some(p) => (p, n),
            None => (kind.look(0).unwrap_or_else(|| kind.default_params()), 0),
        };
        let uid = self.push(params)?;
        if let Some(f) = self.stack.last_mut() {
            f.look = Some(n as u8 + 1);
        }
        Ok(uid)
    }

    /// Adds a filter with these parameters at the bottom.
    pub fn push(&mut self, params: FilterParams) -> Result<u32, StackFull> {
        if self.stack.len() >= MAX_FILTERS {
            return Err(StackFull);
        }
        let uid = self.next_uid();
        self.stack.push(FilterInstance::new(uid, params));
        Ok(uid)
    }

    pub fn find(&self, uid: u32) -> Option<&FilterInstance> {
        self.stack.iter().find(|f| f.uid == uid)
    }

    pub fn find_mut(&mut self, uid: u32) -> Option<&mut FilterInstance> {
        self.stack.iter_mut().find(|f| f.uid == uid)
    }

    /// Removes the filter with this uid; true if it was there.
    pub fn remove(&mut self, uid: u32) -> bool {
        let n = self.stack.len();
        self.stack.retain(|f| f.uid != uid);
        self.stack.len() != n
    }

    /// Clamps every value, drops filters past the 15th and repairs missing or duplicate uids.
    pub fn clamp(&mut self) {
        self.stack.truncate(MAX_FILTERS);
        let mut seen: Vec<u32> = Vec::new();
        let mut next = self.next_uid();
        for f in &mut self.stack {
            if f.uid == 0 || seen.contains(&f.uid) {
                f.uid = next;
                next += 1;
            }
            seen.push(f.uid);
            f.clamp();
        }
    }

    /// True when the stack changes nothing (empty, or every filter switched off).
    pub fn is_neutral(&self) -> bool {
        self.stack.iter().all(|f| !f.enabled)
    }

    /// Equality for history: ignores the UI-only `collapsed`.
    pub fn same_edit(&self, other: &Settings) -> bool {
        self.stack.len() == other.stack.len()
            && self.stack.iter().zip(&other.stack).all(|(a, b)| {
                let mut b = b.clone();
                b.collapsed = a.collapsed;
                *a == b
            })
    }

    /// Settings from JSON, plus the `kind` of every filter that was dropped because it is unknown.
    pub fn from_json(json: &str) -> Result<(Settings, Vec<String>), serde_json::Error> {
        let raw: RawSettings = serde_json::from_str(json)?;
        raw.into_settings()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&RawSettings::from(self)).unwrap_or_default()
    }
}

impl Serialize for Settings {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        RawSettings::from(self).serialize(s)
    }
}

impl<'de> Deserialize<'de> for Settings {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = RawSettings::deserialize(d)?;
        raw.into_settings()
            .map(|(s, _)| s)
            .map_err(serde::de::Error::custom)
    }
}

// ---------------------------------------------------------------- the file form

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct RawSettings {
    format: String,
    version: u32,
    stack: Vec<RawInstance>,
}

impl Default for RawSettings {
    fn default() -> Self {
        Self {
            format: FORMAT.to_string(),
            version: VERSION,
            stack: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct RawInstance {
    uid: u32,
    kind: String,
    enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<u8>,
    blend: serde_json::Value,
    mix: f32,
    opacity: f32,
    params: serde_json::Value,
    locals: Vec<LocalAdj>,
    locals_enabled: bool,
    collapsed: bool,
}

impl Default for RawInstance {
    fn default() -> Self {
        Self {
            uid: 0,
            kind: String::new(),
            enabled: true,
            look: None,
            blend: serde_json::Value::Null,
            mix: MIX_RANGE.default,
            opacity: FILTER_OPACITY_RANGE.default,
            params: serde_json::Value::Null,
            locals: Vec::new(),
            locals_enabled: true,
            collapsed: false,
        }
    }
}

impl From<&FilterInstance> for RawInstance {
    fn from(f: &FilterInstance) -> Self {
        Self {
            uid: f.uid,
            kind: f.kind().id().to_string(),
            enabled: f.enabled,
            look: f.look,
            blend: serde_json::to_value(f.blend).unwrap_or_default(),
            mix: f.mix,
            opacity: f.opacity,
            params: f.params.to_value(),
            locals: f.locals.clone(),
            locals_enabled: f.locals_enabled,
            collapsed: f.collapsed,
        }
    }
}

impl From<&Settings> for RawSettings {
    fn from(s: &Settings) -> Self {
        Self {
            format: FORMAT.to_string(),
            version: VERSION,
            stack: s.stack.iter().map(RawInstance::from).collect(),
        }
    }
}

impl RawSettings {
    fn into_settings(self) -> Result<(Settings, Vec<String>), serde_json::Error> {
        if !self.format.is_empty() && self.format != FORMAT {
            return Err(serde::de::Error::custom(alloc::format!(
                "not a Colorazo settings file (format \"{}\")",
                self.format
            )));
        }
        let mut dropped = Vec::new();
        let mut stack = Vec::new();
        for r in self.stack {
            let Some(kind) = FilterKind::from_id(&r.kind) else {
                dropped.push(r.kind);
                continue;
            };
            let params = match r.params {
                serde_json::Value::Null => kind.default_params(),
                v => kind.parse_params(v)?,
            };
            stack.push(FilterInstance {
                uid: r.uid,
                enabled: r.enabled,
                look: r.look,
                // An unknown mode name falls back to Normal.
                blend: serde_json::from_value(r.blend).unwrap_or_default(),
                mix: r.mix,
                opacity: r.opacity,
                params,
                locals: r.locals,
                locals_enabled: r.locals_enabled,
                collapsed: r.collapsed,
            });
        }
        let mut s = Settings { stack };
        s.clamp();
        Ok((s, dropped))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifteen_filters_fit_and_the_sixteenth_is_refused() {
        let mut s = Settings::default();
        for i in 0..MAX_FILTERS {
            let k = FilterKind::ALL[i % FilterKind::ALL.len()];
            s.add(k).unwrap();
        }
        assert_eq!(s.stack.len(), 15);
        assert_eq!(s.add(FilterKind::Global), Err(StackFull));
        assert_eq!(s.stack.len(), 15);
        // uids are unique.
        let mut uids: Vec<u32> = s.stack.iter().map(|f| f.uid).collect();
        uids.dedup();
        assert_eq!(uids.len(), 15);
    }

    #[test]
    fn json_round_trip() {
        let mut s = Settings::default();
        s.add_look(FilterKind::Global, 1).unwrap();
        s.add(FilterKind::Hsl).unwrap();
        s.stack[1].blend = BlendMode::Overlay;
        s.stack[1].mix = 60.0;
        s.stack[1].locals.push(LocalAdj::new(
            "Point 1".into(),
            azo_core::settings::LocalShape::point([0.3, 0.4]),
        ));
        let json = s.to_json();
        assert!(json.contains("\"colorazo-settings\""));
        assert!(json.contains("\"kind\": \"global\""));
        let (back, dropped) = Settings::from_json(&json).unwrap();
        assert!(dropped.is_empty());
        assert_eq!(back, s);
        let via_serde: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(via_serde, s);
    }

    #[test]
    fn unknown_kinds_are_dropped_and_values_clamped() {
        let json = r#"{ "format": "colorazo-settings", "version": 1, "stack": [
            { "kind": "time_machine", "params": {} },
            { "kind": "global", "mix": 250, "blend": "no_such_mode",
              "params": { "contrast": 900, "unknown_key": 1 } },
            { "kind": "haze" }
        ] }"#;
        let (s, dropped) = Settings::from_json(json).unwrap();
        assert_eq!(dropped, ["time_machine"]);
        assert_eq!(s.stack.len(), 2);
        assert_eq!(s.stack[0].mix, 100.0);
        assert_eq!(s.stack[0].blend, BlendMode::Normal);
        let FilterParams::Global(g) = &s.stack[0].params else {
            panic!()
        };
        assert_eq!(g.contrast, 100.0);
        assert_eq!(g.brightness, 0.0);
        // uids were missing: now unique and non-zero.
        assert!(s.stack.iter().all(|f| f.uid != 0));
        assert_ne!(s.stack[0].uid, s.stack[1].uid);
    }

    #[test]
    fn other_formats_are_refused() {
        assert!(Settings::from_json(r#"{"format": "silverazo-settings"}"#).is_err());
        assert_eq!(Settings::from_json("{}").unwrap().0, Settings::default());
    }

    #[test]
    fn no_blend_menu_means_normal() {
        let mut s = Settings::default();
        s.add(FilterKind::Borders).unwrap();
        s.stack[0].blend = BlendMode::Multiply;
        s.clamp();
        assert_eq!(s.stack[0].blend, BlendMode::Normal);
    }

    #[test]
    fn reset_restores_the_default_look() {
        let mut s = Settings::default();
        s.add_look(FilterKind::Global, 2).unwrap();
        let f = &mut s.stack[0];
        f.mix = 30.0;
        f.locals.push(LocalAdj::default());
        f.reset(true);
        assert_eq!(f.params, FilterKind::Global.look(0).unwrap());
        assert_eq!(f.mix, 100.0);
        assert_eq!(f.locals.len(), 1);
        f.reset(false);
        assert!(f.locals.is_empty());
    }

    /// Phase 7 acceptance: deleting a filter deletes its adjustments; the others keep theirs, and the
    /// master checkbox survives the JSON round trip.
    #[test]
    fn deleting_a_filter_deletes_its_adjustments() {
        let mut s = Settings::default();
        let a = s.add(FilterKind::Global).unwrap();
        let b = s.add(FilterKind::Global).unwrap();
        for f in &mut s.stack {
            f.locals.push(LocalAdj::new(
                "p".into(),
                azo_core::settings::LocalShape::point([0.5, 0.5]),
            ));
        }
        s.find_mut(b).unwrap().locals_enabled = false;
        assert!(s.remove(a));
        assert_eq!(s.stack.len(), 1);
        assert_eq!(s.stack[0].locals.len(), 1);
        let (back, _) = Settings::from_json(&s.to_json()).unwrap();
        assert!(!back.stack[0].locals_enabled);
        assert_eq!(back, s);
    }
}
