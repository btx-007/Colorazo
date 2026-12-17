//! Shapes shared by several filters (BUILD_PLAN §6.0): the linear gradient `G` of the graduated and two-colour
//! filters. Positions are measured on the whole canvas, so a tile gives the same values as the whole image.

use azo_core::filters::Canvas;
use azo_core::math::smooth;

/// The linear gradient `G(x, y; shift, angle, transition)` (BUILD_PLAN §6.0): 1 on the upper side of a line
/// through `(0.5, 0.5 + 0.5·shift)` (image fractions) at angle θ (0 = horizontal), 0 on the lower side, with a
/// smooth transition of width `T = 0.02 + 0.98·transition` short sides.
#[derive(Clone, Copy, Debug)]
pub struct Gradient {
    nx: f32,
    ny: f32,
    cx: f32,
    cy: f32,
    inv_s: f32,
    half_t: f32,
    ox: f32,
    oy: f32,
}

impl Gradient {
    /// `shift` −1..1, `angle_deg` degrees, `transition` 0..1.
    pub fn new(canvas: &Canvas, shift: f32, angle_deg: f32, transition: f32) -> Self {
        let r = angle_deg.to_radians();
        let s = canvas.w.min(canvas.h).max(1.0);
        Self {
            nx: -libm::sinf(r),
            ny: libm::cosf(r),
            cx: 0.5 * canvas.w,
            cy: (0.5 + 0.5 * shift) * canvas.h,
            inv_s: 1.0 / s,
            half_t: 0.5 * (0.02 + 0.98 * transition.clamp(0.0, 1.0)),
            ox: canvas.ox as f32,
            oy: canvas.oy as f32,
        }
    }

    /// `G` at pixel `(x, y)` of the part being rendered.
    #[inline]
    pub fn at(&self, x: usize, y: usize) -> f32 {
        let px = self.ox + x as f32 + 0.5 - self.cx;
        let py = self.oy + y as f32 + 0.5 - self.cy;
        let d = (px * self.nx + py * self.ny) * self.inv_s;
        1.0 - smooth(-self.half_t, self.half_t, d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_is_one_and_lower_is_zero() {
        let g = Gradient::new(&Canvas::whole(100, 80), 0.0, 0.0, 0.1);
        assert!(g.at(50, 2) > 0.999);
        assert!(g.at(50, 77) < 0.001);
        assert!((g.at(50, 40) - 0.5).abs() < 0.1);
        // Rotated by 180°: the upper side is now at the bottom.
        let g = Gradient::new(&Canvas::whole(100, 80), 0.0, 180.0, 0.1);
        assert!(g.at(50, 77) > 0.999);
    }
}
