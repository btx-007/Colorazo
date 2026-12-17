//! Cross Processing curves (BUILD_PLAN §6.14): per channel `c(x) = lift + (gain − lift)·x^γ`.

use crate::settings::cross_process::Method;

/// One channel curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    pub lift: f32,
    pub gamma: f32,
    pub gain: f32,
}

impl Curve {
    #[inline]
    pub fn at(&self, x: f32) -> f32 {
        self.lift + (self.gain - self.lift) * libm::powf(x.clamp(0.0, 1.0), self.gamma)
    }
}

const fn c(lift: f32, gamma: f32, gain: f32) -> Curve {
    Curve { lift, gamma, gain }
}

/// The R, G, B curves of a method.
pub fn curves(m: Method) -> [Curve; 3] {
    match m {
        Method::N1 => [
            c(0.04, 0.85, 1.00),
            c(0.02, 0.95, 0.98),
            c(0.08, 1.25, 0.85),
        ],
        Method::N2 => [
            c(0.00, 0.80, 1.00),
            c(0.05, 0.90, 1.00),
            c(0.12, 1.30, 0.80),
        ],
        Method::N3 => [
            c(0.06, 1.10, 0.95),
            c(0.00, 0.85, 1.00),
            c(0.10, 1.15, 0.90),
        ],
        Method::N4 => [
            c(0.02, 0.75, 1.00),
            c(0.00, 0.80, 0.97),
            c(0.15, 1.40, 0.75),
        ],
        Method::S1 => [
            c(0.00, 1.15, 1.00),
            c(0.04, 0.95, 1.00),
            c(0.10, 0.85, 0.92),
        ],
        Method::S2 => [
            c(0.08, 1.05, 0.96),
            c(0.00, 1.10, 1.00),
            c(0.05, 0.80, 1.00),
        ],
        Method::S3 => [
            c(0.00, 0.90, 1.00),
            c(0.06, 1.20, 0.94),
            c(0.12, 0.90, 0.90),
        ],
        Method::S4 => [
            c(0.05, 1.25, 1.00),
            c(0.03, 1.05, 0.98),
            c(0.00, 0.75, 1.00),
        ],
    }
}
