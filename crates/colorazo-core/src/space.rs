//! The working space **E** and its colour helpers (BUILD_PLAN §3).
//!
//! The whole filter stack runs on sRGB-*encoded* RGB (`ImageE`, f32, one value per channel, 0..1). Files are
//! read and written in E directly (`azo_io::Transfer::Encoded`), so an empty stack is bit-identical.
//! Filters that need linear light convert with [`lin`] / [`enc`]; tone tools work on Oklab `L` and put the
//! result back with [`set_l`] (hue and chroma kept). Every filter ends with [`fit`].

use alloc::vec::Vec;
use azo_core::color::{
    linear_to_oklab, linear_to_srgb, oklab_to_linear, rgb_to_hsv, srgb_to_linear,
};
use azo_core::image::{GrayF32, ImageF32};
use azo_core::math::{clamp01, smooth, sqrtf};

/// An image in the working space E (sRGB-encoded RGB). Same type as linear images, different meaning.
pub type ImageE = ImageF32;

/// Rec. 709 luma weights (on encoded values: "luma", not luminance).
pub const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// sRGB EOTF: encoded → linear (4096-entry table with linear interpolation, error < 1e-4).
#[inline]
pub fn lin(v: f32) -> f32 {
    srgb_to_linear(v)
}

/// Inverse sRGB EOTF: linear → encoded (table, error < 1e-4). Above 1 (colours past white, before
/// [`fit`]) `v^(1/2.4)` is computed as `∛v · ∛v^(1/4)` (= `v^(1/3 + 1/12)`): a cube root and two square
/// roots instead of a `powf`, which costs ~9× more in the plug-in.
#[inline]
pub fn enc(v: f32) -> f32 {
    if v < 1.0 {
        linear_to_srgb(v)
    } else {
        enc_past_white(v)
    }
}

/// [`enc`] for `v ≥ 1` (and NaN); kept out of line so the common path stays small.
#[cold]
#[inline(never)]
fn enc_past_white(v: f32) -> f32 {
    let c = libm::cbrtf(v);
    1.055 * c * sqrtf(sqrtf(c)) - 0.055
}

/// `x^p` for many `x` and one exponent `p` fixed in advance (a table: relative error < 3e-6, a few
/// multiplications instead of a `powf`). `x ≤ 0` gives 0.
pub struct PowP(azo_core::tables::PowFixed);

impl PowP {
    pub fn new(p: f32) -> Self {
        Self(azo_core::tables::PowFixed::new(p))
    }

    #[inline]
    pub fn at(&self, x: f32) -> f32 {
        if x <= 0.0 {
            0.0
        } else {
            self.0.pow(x)
        }
    }
}

/// Linear RGB of an encoded pixel.
#[inline]
pub fn lin3(p: [f32; 3]) -> [f32; 3] {
    p.map(lin)
}

/// Encoded RGB of a linear pixel.
#[inline]
pub fn enc3(p: [f32; 3]) -> [f32; 3] {
    p.map(enc)
}

/// Luma `Y = 0.2126 r + 0.7152 g + 0.0722 b` (encoded values for [`ImageE`] pixels, linear luminance
/// for linear pixels).
#[inline]
pub fn luma(p: [f32; 3]) -> f32 {
    LUMA[0] * p[0] + LUMA[1] * p[1] + LUMA[2] * p[2]
}

/// Oklab `[L, a, b]` of an encoded pixel.
#[inline]
pub fn oklab(p: [f32; 3]) -> [f32; 3] {
    linear_to_oklab(lin3(clamp3(p)))
}

/// Encoded pixel of an Oklab colour (not clamped; follow with [`fit`]).
#[inline]
pub fn from_oklab(lab: [f32; 3]) -> [f32; 3] {
    let l = oklab_to_linear(lab);
    // Negative linear values (out of gamut) keep their sign through the curve, so `fit` can see them.
    l.map(|v| if v < 0.0 { -enc(-v) } else { enc(v) })
}

/// Chroma and hue (degrees 0..360) of Oklab a, b.
#[inline]
pub fn chroma_hue(a: f32, b: f32) -> (f32, f32) {
    let c = libm::sqrtf(a * a + b * b);
    (c, wrap360(libm::atan2f(b, a).to_degrees()))
}

/// Oklab a, b of chroma `c` and hue `h` (degrees).
#[inline]
pub fn ab_of(c: f32, h: f32) -> (f32, f32) {
    // Tables in quarter degrees (error < 1e-5): `cosf`/`sinf` cost hundreds of plug-in instructions.
    (
        c * azo_core::tables::cos_deg(h),
        c * azo_core::tables::sin_deg(h),
    )
}

/// HSV of an encoded pixel: hue in degrees (the RGB colour wheel: red 0, yellow 60, green 120, cyan 180,
/// blue 240, magenta 300), saturation and value 0..1.
#[inline]
pub fn hsv(p: [f32; 3]) -> (f32, f32, f32) {
    rgb_to_hsv(clamp3(p))
}

/// `HSV(h, s, 1)` scaled so its luma is 0.5: a mid-bright colour of hue `h` (encoded).
pub fn hue_rgb(h: f32, s: f32) -> [f32; 3] {
    let h = wrap360(h) / 60.0;
    let s = clamp01(s);
    let c = |n: f32| {
        let k = (n + h) % 6.0;
        1.0 - s * clamp01((k.min(4.0 - k)).min(1.0))
    };
    let rgb = [c(5.0), c(3.0), c(1.0)];
    let y = luma(rgb).max(1e-6);
    let k = 0.5 / y;
    // Scaling may push a channel above 1 (saturated yellow): fit keeps the luma.
    fit(rgb.map(|v| v * k))
}

/// `Y + k·(p − Y)`: saturation scale (0 = grey, 1 = unchanged), luma kept.
#[inline]
pub fn sat(p: [f32; 3], k: f32) -> [f32; 3] {
    if k == 1.0 {
        return p;
    }
    let y = luma(p);
    p.map(|v| y + k * (v - y))
}

/// The pixel with Oklab lightness `l2` and the same a, b.
#[inline]
pub fn set_l(p: [f32; 3], l2: f32) -> [f32; 3] {
    let [_, a, b] = oklab(p);
    from_oklab([l2, a, b])
}

/// Brings an out-of-range pixel back into 0..1: moves it toward its luma `Y` until every channel fits
/// (luma kept), then clamps. In-range pixels are returned unchanged.
#[inline]
pub fn fit(p: [f32; 3]) -> [f32; 3] {
    if p.iter().all(|v| (0.0..=1.0).contains(v)) {
        return p;
    }
    if p.iter().any(|v| v.is_nan()) {
        return [0.0; 3];
    }
    let y = clamp01(luma(p));
    let mut t = 1.0f32;
    for &v in &p {
        if v > 1.0 && v - y > 1e-9 {
            t = t.min((1.0 - y) / (v - y));
        } else if v < 0.0 && y - v > 1e-9 {
            t = t.min(y / (y - v));
        }
    }
    p.map(|v| clamp01(y + t * (v - y)))
}

/// Clamps each channel to 0..1 (NaN → 0).
#[inline]
pub fn clamp3(p: [f32; 3]) -> [f32; 3] {
    p.map(|v| if v.is_nan() { 0.0 } else { clamp01(v) })
}

/// Warm / cool (`t` −1..1): in linear light multiplies by `(1 + 0.10t, 1 + 0.02t, 1 − 0.12t)` and rescales
/// so the linear luminance stays the same. Encoded in, encoded out.
pub fn warm(p: [f32; 3], t: f32) -> [f32; 3] {
    if t == 0.0 {
        return p;
    }
    let g = [1.0 + 0.10 * t, 1.0 + 0.02 * t, 1.0 - 0.12 * t];
    gain_keep_luminance(p, g)
}

/// Multiplies linear RGB by `g`, then rescales so linear luminance is unchanged. Encoded in and out.
pub fn gain_keep_luminance(p: [f32; 3], g: [f32; 3]) -> [f32; 3] {
    let l = lin3(p);
    let y0 = luma(l);
    let q = [l[0] * g[0], l[1] * g[1], l[2] * g[2]];
    let y1 = luma(q);
    let k = if y1 > 1e-9 { y0 / y1 } else { 1.0 };
    fit(enc3(q.map(|v| v * k)))
}

/// Vibrance (BUILD_PLAN §6.5): raises saturation mostly where it is low, and less on skin hues:
/// `sat(p, 1 + t·(1 − s)²·(1 − 0.6·Wh(h; 25°, 30°, 15°)))`, `s`, `h` = HSV saturation and hue.
#[inline]
pub fn vibrance(p: [f32; 3], t: f32) -> [f32; 3] {
    if t == 0.0 {
        return p;
    }
    let (h, s, _) = hsv(p);
    let skin = hue_window(h, 25.0, 30.0, 15.0);
    let u = 1.0 - s;
    sat(p, 1.0 + t * u * u * (1.0 - 0.6 * skin))
}

/// Rotates the Oklab hue of a pixel by `deg` degrees (lightness and chroma kept; not fitted).
#[inline]
pub fn rotate_hue(p: [f32; 3], deg: f32) -> [f32; 3] {
    if deg == 0.0 {
        return p;
    }
    let [l, a, b] = oklab(p);
    let (c, s) = (
        azo_core::tables::cos_deg(deg),
        azo_core::tables::sin_deg(deg),
    );
    from_oklab([l, a * c - b * s, a * s + b * c])
}

/// Shadow weight: 1 at black, 0 from mid-grey up.
#[inline]
pub fn w_s(l: f32) -> f32 {
    1.0 - smooth(0.0, 0.5, l)
}
/// Highlight weight: 0 up to mid-grey, 1 at white.
#[inline]
pub fn w_h(l: f32) -> f32 {
    smooth(0.5, 1.0, l)
}
/// Midtone weight: 1 at mid-grey, 0 at black and white.
#[inline]
pub fn w_m(l: f32) -> f32 {
    let d = 2.0 * l - 1.0;
    1.0 - d * d
}

/// Signed hue difference `a − b` in degrees, wrapped to −180..180.
#[inline]
pub fn hue_diff(a: f32, b: f32) -> f32 {
    wrap360(a - b + 180.0) - 180.0
}

/// `h` wrapped into 0..360 (`f32::rem_euclid` needs the standard library).
#[inline]
pub fn wrap360(h: f32) -> f32 {
    if !h.is_finite() {
        return 0.0;
    }
    let r = h - 360.0 * libm::floorf(h / 360.0);
    if r >= 360.0 {
        0.0
    } else {
        r
    }
}

/// Hue window `Wh(h; centre, width, soft)`: 1 within `width/2` of `centre`, a smooth fall-off over `soft`
/// degrees, 0 beyond (wraps at 360°).
#[inline]
pub fn hue_window(h: f32, centre: f32, width: f32, soft: f32) -> f32 {
    let d = hue_diff(h, centre).abs();
    let half = width / 2.0;
    if d <= half {
        1.0
    } else if soft <= 0.0 {
        0.0
    } else {
        1.0 - smooth(half, half + soft, d)
    }
}

/// Colour weight factor: hue-based weights are multiplied by this so greys are not hit.
#[inline]
pub fn colour_weight(s: f32) -> f32 {
    smooth(0.05, 0.2, s)
}

/// Foliage mask `F(p) = Wh(h; 105°, 90°, 25°) · smooth(0.12, 0.3, s) · smooth(0.05, 0.15, v)`.
#[inline]
pub fn foliage(p: [f32; 3]) -> f32 {
    let (h, s, v) = hsv(p);
    hue_window(h, 105.0, 90.0, 25.0) * smooth(0.12, 0.3, s) * smooth(0.05, 0.15, v)
}

/// Encoded image → linear image.
pub fn to_linear(img: &ImageE) -> ImageF32 {
    map_image(img, lin3)
}

/// Linear image → encoded image.
pub fn to_encoded(img: &ImageF32) -> ImageE {
    map_image(img, enc3)
}

/// Applies `f` to every pixel (in parallel with the `std` feature).
pub fn map_image(img: &ImageF32, f: impl Fn([f32; 3]) -> [f32; 3] + Sync + Send) -> ImageF32 {
    let mut out = img.clone();
    azo_core::par::for_each_chunk_mut(&mut out.data, |_, chunk| {
        for p in chunk {
            *p = f(*p);
        }
    });
    out
}

/// Applies `f(index, pixel)` to every pixel in place.
pub fn map_indexed(img: &mut ImageF32, f: impl Fn(usize, [f32; 3]) -> [f32; 3] + Sync + Send) {
    azo_core::par::for_each_chunk_mut(&mut img.data, |start, chunk| {
        for (j, p) in chunk.iter_mut().enumerate() {
            *p = f(start + j, *p);
        }
    });
}

/// Oklab of every pixel: the `L` plane as a gray image plus `a`, `b` per pixel.
pub fn split_oklab(img: &ImageE) -> (GrayF32, Vec<[f32; 2]>) {
    // One parallel conversion, then two parallel copies (the copies cost far less than the conversion).
    let n = img.data.len();
    let mut lab = alloc::vec![[0.0f32; 3]; n];
    let src = &img.data;
    azo_core::par::for_each_chunk_mut(&mut lab, |start, chunk| {
        for (j, v) in chunk.iter_mut().enumerate() {
            *v = oklab(src[start + j]);
        }
    });
    let mut l = alloc::vec![0.0f32; n];
    azo_core::par::for_each_chunk_mut(&mut l, |start, chunk| {
        for (j, v) in chunk.iter_mut().enumerate() {
            *v = lab[start + j][0];
        }
    });
    let mut ab = alloc::vec![[0.0f32; 2]; n];
    azo_core::par::for_each_chunk_mut(&mut ab, |start, chunk| {
        for (j, v) in chunk.iter_mut().enumerate() {
            let [_, a, b] = lab[start + j];
            *v = [a, b];
        }
    });
    (
        GrayF32 {
            w: img.w,
            h: img.h,
            data: l,
        },
        ab,
    )
}

/// Puts a changed `L` plane back: pixels whose `L` did not change keep their exact value.
pub fn merge_l(img: &ImageE, l_old: &GrayF32, l_new: &GrayF32, ab: &[[f32; 2]]) -> ImageE {
    let mut out = img.clone();
    map_indexed(&mut out, |i, p| {
        if l_new.data[i] == l_old.data[i] {
            p
        } else {
            let [a, b] = ab[i];
            fit(from_oklab([l_new.data[i], a, b]))
        }
    });
    out
}

/// Encoded pixel from HSV (hue degrees, saturation and value 0..1): the inverse of [`hsv`].
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = wrap360(h) / 60.0;
    let c = |n: f32| {
        let k = (n + h) % 6.0;
        v - v * s * clamp01(k.min(4.0 - k).min(1.0))
    };
    [c(5.0), c(3.0), c(1.0)]
}

/// The pixel with its HSV hue set to `h` (saturation and value kept).
#[inline]
pub fn with_hsv_hue(p: [f32; 3], h: f32) -> [f32; 3] {
    let (_, s, v) = hsv(p);
    hsv_to_rgb(h, s, v)
}

/// One channel of an image as a gray image.
pub fn channel(img: &ImageF32, c: usize) -> GrayF32 {
    GrayF32 {
        w: img.w,
        h: img.h,
        data: img.data.iter().map(|p| p[c]).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_tables_are_accurate() {
        let mut worst = 0.0f32;
        for i in 0..=4096 {
            let v = i as f32 / 4096.0;
            let exact_lin = if v <= 0.04045 {
                v / 12.92
            } else {
                libm::powf((v + 0.055) / 1.055, 2.4)
            };
            worst = worst.max((lin(v) - exact_lin).abs());
            let exact_enc = if v <= 0.003_130_8 {
                v * 12.92
            } else {
                1.055 * libm::powf(v, 1.0 / 2.4) - 0.055
            };
            worst = worst.max((enc(v) - exact_enc).abs());
        }
        assert!(worst < 1e-4, "{worst}");
    }

    #[test]
    fn hue_rgb_has_mid_luma_and_the_right_hue() {
        for h in [0.0, 30.0, 60.0, 120.0, 180.0, 240.0, 270.0, 300.0] {
            let c = hue_rgb(h, 0.6);
            assert!((luma(c) - 0.5).abs() < 0.02, "{h}: {c:?}");
            let (hh, _, _) = hsv(c);
            assert!(hue_diff(hh, h).abs() < 1.0, "{h} → {hh}");
        }
        assert_eq!(hue_rgb(123.0, 0.0), [0.5; 3]);
    }

    #[test]
    fn fit_keeps_luma_and_range() {
        let p = [1.4, 0.5, -0.2];
        let q = fit(p);
        assert!(q.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!((luma(q) - luma(p)).abs() < 1e-5);
        assert_eq!(fit([0.2, 0.3, 0.4]), [0.2, 0.3, 0.4]);
        assert_eq!(fit([f32::NAN, 0.0, 0.0]), [0.0; 3]);
    }

    #[test]
    fn set_l_keeps_hue_and_oklab_round_trips() {
        let p = [0.6, 0.5, 0.4];
        let q = set_l(p, oklab(p)[0]);
        for c in 0..3 {
            assert!((p[c] - q[c]).abs() < 1e-3, "{p:?} {q:?}");
        }
        let darker = set_l(p, 0.45);
        let (_, h0) = chroma_hue(oklab(p)[1], oklab(p)[2]);
        let (_, h1) = chroma_hue(oklab(darker)[1], oklab(darker)[2]);
        assert!(hue_diff(h0, h1).abs() < 2.0);
    }

    #[test]
    fn warm_keeps_luminance_and_shifts_colour() {
        let p = [0.5, 0.5, 0.5];
        let w = warm(p, 1.0);
        assert!(w[0] > w[2]);
        assert!((luma(lin3(w)) - luma(lin3(p))).abs() < 2e-3);
        assert_eq!(warm(p, 0.0), p);
    }

    #[test]
    fn hue_window_wraps() {
        assert_eq!(hue_window(355.0, 5.0, 30.0, 10.0), 1.0);
        assert_eq!(hue_window(180.0, 5.0, 30.0, 10.0), 0.0);
        let mid = hue_window(25.0, 5.0, 30.0, 10.0);
        assert!(mid > 0.0 && mid < 1.0);
    }
}
