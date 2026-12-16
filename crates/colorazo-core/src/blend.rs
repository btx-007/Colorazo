//! Blending modes (BUILD_PLAN §5.2, guide pp. 130–133). Per channel on encoded values: `a` = the filter's
//! input (base), `b` = the filter's result (blend).

use serde::{Deserialize, Serialize};

/// The 14 modes, in menu order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    #[default]
    Normal,
    Darken,
    Multiply,
    ColorBurn,
    Lighten,
    Screen,
    Screen2,
    ColorDodge,
    Overlay,
    SoftLight,
    HardLight,
    Relighten,
    Difference,
    Exclusion,
}

/// Menu groups (shown with separators between them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendGroup {
    Normal,
    Darken,
    Lighten,
    Contrast,
    Difference,
}

impl BlendMode {
    pub const ALL: [BlendMode; 14] = [
        BlendMode::Normal,
        BlendMode::Darken,
        BlendMode::Multiply,
        BlendMode::ColorBurn,
        BlendMode::Lighten,
        BlendMode::Screen,
        BlendMode::Screen2,
        BlendMode::ColorDodge,
        BlendMode::Overlay,
        BlendMode::SoftLight,
        BlendMode::HardLight,
        BlendMode::Relighten,
        BlendMode::Difference,
        BlendMode::Exclusion,
    ];

    /// English menu name.
    pub fn name(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Darken => "Darken",
            BlendMode::Multiply => "Multiply",
            BlendMode::ColorBurn => "Color Burn",
            BlendMode::Lighten => "Lighten",
            BlendMode::Screen => "Screen",
            BlendMode::Screen2 => "Screen ×2",
            BlendMode::ColorDodge => "Color Dodge",
            BlendMode::Overlay => "Overlay",
            BlendMode::SoftLight => "Soft Light",
            BlendMode::HardLight => "Hard Light",
            BlendMode::Relighten => "Relighten",
            BlendMode::Difference => "Difference",
            BlendMode::Exclusion => "Exclusion",
        }
    }

    /// Translation key of the menu name.
    pub fn name_key(self) -> &'static str {
        match self {
            BlendMode::Normal => "blend.normal",
            BlendMode::Darken => "blend.darken",
            BlendMode::Multiply => "blend.multiply",
            BlendMode::ColorBurn => "blend.color_burn",
            BlendMode::Lighten => "blend.lighten",
            BlendMode::Screen => "blend.screen",
            BlendMode::Screen2 => "blend.screen2",
            BlendMode::ColorDodge => "blend.color_dodge",
            BlendMode::Overlay => "blend.overlay",
            BlendMode::SoftLight => "blend.soft_light",
            BlendMode::HardLight => "blend.hard_light",
            BlendMode::Relighten => "blend.relighten",
            BlendMode::Difference => "blend.difference",
            BlendMode::Exclusion => "blend.exclusion",
        }
    }

    pub fn group(self) -> BlendGroup {
        use BlendMode::*;
        match self {
            Normal => BlendGroup::Normal,
            Darken | Multiply | ColorBurn => BlendGroup::Darken,
            Lighten | Screen | Screen2 | ColorDodge => BlendGroup::Lighten,
            Overlay | SoftLight | HardLight | Relighten => BlendGroup::Contrast,
            Difference | Exclusion => BlendGroup::Difference,
        }
    }

    /// Blends one channel.
    #[inline]
    pub fn channel(self, a: f32, b: f32) -> f32 {
        match self {
            BlendMode::Normal => b,
            BlendMode::Darken => a.min(b),
            BlendMode::Multiply => a * b,
            BlendMode::ColorBurn => color_burn(a, b),
            BlendMode::Lighten => a.max(b),
            BlendMode::Screen => screen(a, b),
            BlendMode::Screen2 => screen(screen(a, b), b),
            BlendMode::ColorDodge => color_dodge(a, b),
            BlendMode::Overlay => overlay(a, b),
            BlendMode::SoftLight => soft_light(a, b),
            BlendMode::HardLight => overlay(b, a),
            BlendMode::Relighten => relighten(a, b),
            BlendMode::Difference => (a - b).abs(),
            BlendMode::Exclusion => a + b - 2.0 * a * b,
        }
    }

    /// Blends a pixel.
    #[inline]
    pub fn pixel(self, a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            self.channel(a[0], b[0]),
            self.channel(a[1], b[1]),
            self.channel(a[2], b[2]),
        ]
    }
}

#[inline]
pub fn screen(a: f32, b: f32) -> f32 {
    1.0 - (1.0 - a) * (1.0 - b)
}

#[inline]
pub fn overlay(a: f32, b: f32) -> f32 {
    if a < 0.5 {
        2.0 * a * b
    } else {
        1.0 - 2.0 * (1.0 - a) * (1.0 - b)
    }
}

#[inline]
pub fn color_burn(a: f32, b: f32) -> f32 {
    if b <= 0.0 {
        0.0
    } else {
        1.0 - ((1.0 - a) / b).min(1.0)
    }
}

#[inline]
pub fn color_dodge(a: f32, b: f32) -> f32 {
    if b >= 1.0 {
        1.0
    } else {
        (a / (1.0 - b)).min(1.0)
    }
}

/// W3C compositing "soft-light".
#[inline]
pub fn soft_light(a: f32, b: f32) -> f32 {
    if b <= 0.5 {
        a - (1.0 - 2.0 * b) * a * (1.0 - a)
    } else {
        let d = if a <= 0.25 {
            ((16.0 * a - 12.0) * a + 4.0) * a
        } else {
            libm::sqrtf(a)
        };
        a + (2.0 * b - 1.0) * (d - a)
    }
}

/// `b < 0.5 ? 2ab : a^(1 / (1 + 2(2b − 1)))`: neutral at b = 0.5, brightens with a gamma power.
#[inline]
pub fn relighten(a: f32, b: f32) -> f32 {
    if b < 0.5 {
        2.0 * a * b
    } else {
        libm::powf(a.max(0.0), 1.0 / (1.0 + 2.0 * (2.0 * b - 1.0)))
    }
}

/// Soft light of a pixel with a colour (used by many filters as "tint").
#[inline]
pub fn soft_light3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        soft_light(a[0], b[0]),
        soft_light(a[1], b[1]),
        soft_light(a[2], b[2]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mode matches its formula on a 17×17 grid of (a, b) (BUILD_PLAN §12 phase 1).
    #[test]
    fn modes_match_their_formulas() {
        let grid: alloc::vec::Vec<f32> = (0..17).map(|i| i as f32 / 16.0).collect();
        for &a in &grid {
            for &b in &grid {
                let want = |m: BlendMode| -> f32 {
                    match m {
                        BlendMode::Normal => b,
                        BlendMode::Darken => a.min(b),
                        BlendMode::Multiply => a * b,
                        BlendMode::ColorBurn => {
                            if b == 0.0 {
                                0.0
                            } else {
                                1.0 - ((1.0 - a) / b).min(1.0)
                            }
                        }
                        BlendMode::Lighten => a.max(b),
                        BlendMode::Screen => 1.0 - (1.0 - a) * (1.0 - b),
                        BlendMode::Screen2 => {
                            let s = 1.0 - (1.0 - a) * (1.0 - b);
                            1.0 - (1.0 - s) * (1.0 - b)
                        }
                        BlendMode::ColorDodge => {
                            if b == 1.0 {
                                1.0
                            } else {
                                (a / (1.0 - b)).min(1.0)
                            }
                        }
                        BlendMode::Overlay => {
                            if a < 0.5 {
                                2.0 * a * b
                            } else {
                                1.0 - 2.0 * (1.0 - a) * (1.0 - b)
                            }
                        }
                        BlendMode::SoftLight => {
                            if b <= 0.5 {
                                a - (1.0 - 2.0 * b) * a * (1.0 - a)
                            } else {
                                let d = if a <= 0.25 {
                                    ((16.0 * a - 12.0) * a + 4.0) * a
                                } else {
                                    a.sqrt()
                                };
                                a + (2.0 * b - 1.0) * (d - a)
                            }
                        }
                        BlendMode::HardLight => {
                            if b < 0.5 {
                                2.0 * a * b
                            } else {
                                1.0 - 2.0 * (1.0 - a) * (1.0 - b)
                            }
                        }
                        BlendMode::Relighten => {
                            if b < 0.5 {
                                2.0 * a * b
                            } else {
                                a.powf(1.0 / (1.0 + 2.0 * (2.0 * b - 1.0)))
                            }
                        }
                        BlendMode::Difference => (a - b).abs(),
                        BlendMode::Exclusion => a + b - 2.0 * a * b,
                    }
                };
                for m in BlendMode::ALL {
                    let (got, exp) = (m.channel(a, b), want(m));
                    assert!(
                        (got - exp).abs() < 1e-6,
                        "{m:?} a={a} b={b}: {got} vs {exp}"
                    );
                    assert!((0.0..=1.0).contains(&got), "{m:?} a={a} b={b}: {got}");
                }
            }
        }
    }

    #[test]
    fn relighten_is_neutral_at_half() {
        for i in 0..=16 {
            let a = i as f32 / 16.0;
            assert!((relighten(a, 0.5) - a).abs() < 1e-6);
        }
    }

    #[test]
    fn menu_groups_are_in_order() {
        let groups: alloc::vec::Vec<_> = BlendMode::ALL.iter().map(|m| m.group()).collect();
        let mut seen = alloc::vec::Vec::new();
        for g in groups {
            if seen.last() != Some(&g) {
                assert!(!seen.contains(&g), "group {g:?} split in the menu");
                seen.push(g);
            }
        }
        assert_eq!(seen.len(), 5);
    }
}
