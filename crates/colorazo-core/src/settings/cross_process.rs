//! Cross Processing · `cross_process` (BUILD_PLAN §6.14). The curves are in `presets::cross`.

use super::*;
use serde::{Deserialize, Serialize};

/// N = negative film in slide chemistry, S = slide film in negative chemistry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Method {
    #[default]
    N1,
    N2,
    N3,
    N4,
    S1,
    S2,
    S3,
    S4,
}

impl Method {
    pub const ALL: [Method; 8] = [
        Method::N1,
        Method::N2,
        Method::N3,
        Method::N4,
        Method::S1,
        Method::S2,
        Method::S3,
        Method::S4,
    ];
}

pub const STRENGTH_RANGE: Range = pct(60.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub strength: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::N1,
            strength: STRENGTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
    }
}
