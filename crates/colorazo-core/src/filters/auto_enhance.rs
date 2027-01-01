//! Auto Enhance · `auto_enhance` (filter 66; not in the reference guide). Looks at the photo, decides what it
//! lacks and applies a little of several corrections at once: a flat photo gets a lot, a punchy one little.
//!
//! 1. **Measure** ([`Analysis::of`]): a small copy of the photo (long side [`SMALL`]) gives the spread of
//!    lightness, colourfulness, veil and colour cast.
//! 2. **Decide** ([`Recipe::from`]): plain rules turn the numbers into amounts.
//! 3. **Apply**: cast, haze, tone curve on the edge-preserving base of Oklab `L` (details are kept and
//!    strengthened separately), then colour. The sliders scale the amounts.
//!
//! The constants are tuned by eye on real photos (`docs/tuning.md`).

use super::{compose, FilterCtx};
use crate::registry::FilterInfo;
use crate::settings::auto_enhance::{Params, PhotoType};
use crate::space::{
    chroma_hue, fit, from_oklab, hue_window, map_image, oklab, split_oklab, to_encoded, to_linear,
    ImageE,
};
use crate::stats::Stats;
use alloc::vec::Vec;
use azo_core::filters::haze;
use azo_core::image::{GrayF32, ImageF32};
use azo_core::math::{clamp01, lerp, powf, roundf, smooth, sqrtf};

pub const INFO: FilterInfo = FilterInfo {
    id: "auto_enhance",
    name: "Auto Enhance",
    name_key: "filter.auto_enhance",
    page: 0,
    blend_allowed: true,
    // The decision needs the whole photo; PhotoCraft's plug-ins only see tiles.
    plugin_safe: false,
    needs_stats: true,
    looks: &[
        "Standard",
        "Gentle",
        "Strong",
        "Light Only",
        "Color Only",
        "Landscape",
        "Portrait",
    ],
};

pub fn look(n: usize) -> Option<Params> {
    let d = Params::default();
    Some(match n {
        0 => d,
        1 => Params {
            strength: 30.0,
            ..d
        },
        2 => Params {
            strength: 80.0,
            ..d
        },
        3 => Params { color: -100.0, ..d },
        4 => Params {
            light: -100.0,
            detail: -100.0,
            ..d
        },
        5 => Params {
            photo_type: PhotoType::Landscape,
            ..d
        },
        6 => Params {
            photo_type: PhotoType::Portrait,
            ..d
        },
        _ => return None,
    })
}

/// Long side of the copy that is measured, pixels.
const SMALL: u32 = 512;
/// Radius of the edge-preserving base, % of the short side, and its edge threshold.
const BASE_RADIUS_PCT: f32 = 3.0;
const BASE_EPS: f32 = 0.006;
/// Oklab lightness the middle of a normal photo is drawn to (18 % grey is 0.57).
const MID: f32 = 0.57;

/// What was measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Analysis {
    /// Oklab lightness below which 0.5, 5, 50, 95 and 99.5 % of the pixels lie.
    pub p: [f32; 5],
    /// Share of dark (`L < 0.3`) and of nearly white pixels.
    pub dark: f32,
    pub white: f32,
    /// Mean Oklab chroma.
    pub chroma: f32,
    /// Mean a, b of the nearly neutral pixels, and their share of the photo.
    pub cast: [f32; 2],
    pub neutral: f32,
    /// Veil: median of the dark channel relative to the light of the air, 0..1, and that light.
    pub veil: f32,
    pub air: f32,
}

/// A copy with the long side at most `SMALL`, every pixel the mean of a block.
fn reduced(img: &ImageE) -> ImageF32 {
    let f = img.w.max(img.h).div_ceil(SMALL).max(1);
    if f == 1 {
        return img.clone();
    }
    let (w, h) = ((img.w / f).max(1), (img.h / f).max(1));
    let mut out = ImageF32::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (mut s, mut n) = ([0.0f32; 3], 0.0f32);
            for yy in y * f..((y + 1) * f).min(img.h) {
                for xx in x * f..((x + 1) * f).min(img.w) {
                    let p = img.data[(yy * img.w + xx) as usize];
                    for c in 0..3 {
                        s[c] += p[c];
                    }
                    n += 1.0;
                }
            }
            out.data[(y * w + x) as usize] = s.map(|v| v / n);
        }
    }
    out
}

impl Analysis {
    pub fn of(img: &ImageE) -> Self {
        let small = reduced(img);
        let n = small.data.len().max(1);
        let mut l: Vec<f32> = Vec::with_capacity(n);
        let (mut dark, mut white, mut chroma) = (0usize, 0usize, 0.0f32);
        let (mut cast, mut weight) = ([0.0f32; 2], 0.0f32);
        let mut low: Vec<f32> = Vec::with_capacity(n);
        for p in &small.data {
            let [v, a, b] = oklab(*p);
            let c = sqrtf(a * a + b * b);
            l.push(v);
            dark += usize::from(v < 0.3);
            white += usize::from(p.iter().all(|c| *c > 0.98));
            chroma += c;
            // Neither black nor burnt-out pixels say anything about the colour of the light.
            let w = (1.0 - smooth(0.03, 0.06, c))
                * smooth(0.2, 0.35, v)
                * (1.0 - smooth(0.96, 0.99, v));
            cast[0] += w * a;
            cast[1] += w * b;
            weight += w;
            low.push(crate::space::lin(p[0].min(p[1]).min(p[2])));
        }
        l.sort_unstable_by(f32::total_cmp);
        low.sort_unstable_by(f32::total_cmp);
        let at = |v: &[f32], q: f32| {
            v.get(((v.len() as f32 - 1.0) * q) as usize)
                .copied()
                .unwrap_or(0.0)
        };
        let air = haze::atmospheric_light(&to_linear(&small));
        let nf = n as f32;
        Self {
            p: [0.005, 0.05, 0.5, 0.95, 0.995].map(|q| at(&l, q)),
            dark: dark as f32 / nf,
            white: white as f32 / nf,
            chroma: chroma / nf,
            cast: cast.map(|v| if weight > 0.0 { v / weight } else { 0.0 }),
            neutral: weight / nf,
            // The darkest quarter of the dark channel: a real veil lies on the dark parts too, a white wall
            // or an overcast sky does not.
            veil: clamp01(at(&low, 0.25) / air.max(0.05)),
            air,
        }
    }

    fn to_stats(self) -> Stats {
        let mut values = self.p.to_vec();
        values.extend([
            self.dark,
            self.white,
            self.chroma,
            self.cast[0],
            self.cast[1],
            self.neutral,
            self.veil,
            self.air,
        ]);
        Stats { values }
    }

    fn from_stats(s: &Stats) -> Option<Self> {
        let v: &[f32; 13] = s.values.as_slice().try_into().ok()?;
        Some(Self {
            p: [v[0], v[1], v[2], v[3], v[4]],
            dark: v[5],
            white: v[6],
            chroma: v[7],
            cast: [v[8], v[9]],
            neutral: v[10],
            veil: v[11],
            air: v[12],
        })
    }
}

/// How much of each correction the photo gets (at strength 50).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recipe {
    /// Lightness that becomes black / white.
    pub black: f32,
    pub white: f32,
    /// Shift of the middle tones (Oklab lightness).
    pub mid: f32,
    /// Opening of the shadows and holding back of the highlights, 0..1.
    pub shadows: f32,
    pub highlights: f32,
    /// S-shaped contrast, 0..1.
    pub contrast: f32,
    /// Extra local contrast, as a fraction.
    pub detail: f32,
    /// Haze removal, 0..1.
    pub haze: f32,
    /// Extra chroma for weak colours, as a fraction.
    pub vibrance: f32,
    /// Deeper blue skies, 0..1.
    pub sky: f32,
    /// Share of the colour cast that is removed.
    pub cast: f32,
    /// Care for skin-coloured areas: 0 = none, 1 = their fine texture is not strengthened, 2 = nor is
    /// their coarser texture.
    pub skin: f32,
}

impl Recipe {
    pub fn from(a: &Analysis) -> Self {
        let [lo, p5, m, p95, hi] = a.p;
        // Night and other deliberately dark photos keep their mood.
        let day = smooth(0.2, 0.55, m);
        let spread = p95 - p5;
        let flat = clamp01((0.72 - spread) / 0.45);
        // A photo that is one pale veil (fog) is meant to be pale.
        let fog = smooth(0.35, 0.7, a.veil) * (1.0 - smooth(0.02, 0.06, a.chroma));
        let mid = if m < MID {
            (0.45 * (MID - m)).min(0.10) * lerp(0.25, 1.0, day)
        } else {
            (0.35 * (MID + 0.08 - m)).clamp(-0.07, 0.0) - 0.03 * smooth(0.02, 0.2, a.white)
        };
        let black = (lo - 0.13).clamp(0.0, 0.25) * lerp(0.55, 0.3, fog);
        let white = 1.0 - (0.98 - hi).clamp(0.0, 0.2) * lerp(0.2, 0.7, day);
        let c = a.cast;
        let size = sqrtf(c[0] * c[0] + c[1] * c[1]);
        // Warm light is usually wanted (evening sun, lamps), a blue or green tint hardly ever.
        let warm = smooth(0.0, 0.02, c[1]);
        Self {
            black,
            white,
            mid,
            shadows: (0.08 + 0.32 * smooth(0.05, 0.45, a.dark)) * lerp(0.35, 1.0, day),
            highlights: 0.5 * smooth(0.85, 0.99, p95),
            contrast: 0.12 + 0.30 * flat * (1.0 - 0.5 * fog),
            detail: 0.18 + 0.22 * flat,
            haze: 0.40 * smooth(0.12, 0.55, a.veil) * (1.0 - 0.5 * fog),
            vibrance: (0.10 + 0.40 * clamp01((0.12 - a.chroma) / 0.09))
                * lerp(0.5, 1.0, day)
                * (1.0 - 0.4 * smooth(0.35, 0.7, a.veil)),
            sky: 0.5,
            cast: 0.35
                * lerp(1.0, 0.4, warm)
                * smooth(0.008, 0.02, size)
                * smooth(0.1, 0.4, a.neutral),
            skin: 1.0,
        }
    }

    /// The recipe for a kind of photo.
    pub fn for_type(self, t: PhotoType) -> Self {
        match t {
            PhotoType::General => self,
            PhotoType::Landscape => Self {
                detail: self.detail * 1.25,
                haze: self.haze * 1.25,
                vibrance: self.vibrance * 1.15,
                sky: 0.8,
                skin: 0.0,
                ..self
            },
            PhotoType::Portrait => Self {
                // Hard contrast deepens the shadows under the eyes and burns out foreheads.
                black: self.black * 0.6,
                white: 1.0 - (1.0 - self.white) * 0.7,
                contrast: self.contrast * 0.5,
                shadows: self.shadows + 0.06,
                detail: self.detail * 0.5,
                haze: self.haze * 0.4,
                vibrance: self.vibrance * 0.7,
                sky: 0.2,
                skin: 2.0,
                ..self
            },
        }
    }

    /// The recipe with the sliders applied: `light`, `color`, `detail` are factors (1 = as measured).
    fn scaled(self, light: f32, color: f32, detail: f32) -> Self {
        Self {
            black: self.black * light.min(1.4),
            white: 1.0 - (1.0 - self.white) * light.min(1.4),
            mid: self.mid * light,
            shadows: (self.shadows * light).min(0.9),
            highlights: (self.highlights * light).min(0.9),
            contrast: (self.contrast * light).min(0.8),
            detail: self.detail * detail,
            haze: (self.haze * detail).min(0.7),
            vibrance: self.vibrance * color,
            sky: (self.sky * color).min(1.0),
            cast: (self.cast * color).min(0.9),
            skin: self.skin,
        }
    }

    /// The tone curve on Oklab lightness: levels, middle, shadows, highlights, contrast.
    pub fn curve(&self, l: f32) -> f32 {
        let x = clamp01((l - self.black) / (self.white - self.black).max(0.2));
        // A power curve moves the middle and keeps black and white.
        let g = libm::logf((MID + self.mid).clamp(0.3, 0.8)) / libm::logf(MID);
        let mut y = powf(x, g);
        // Shadows: a bump between black and the middle; highlights: pressed together above 0.75.
        let s = y * (1.0 - smooth(0.0, 0.55, y));
        y += 0.9 * self.shadows * s;
        let h = smooth(0.7, 1.0, y) * (1.0 - y);
        y -= 0.6 * self.highlights * h;
        // Contrast around the middle, easing out toward black and white.
        let d = y - MID;
        let side = if d < 0.0 { 0.65 } else { 0.9 };
        y += self.contrast * d * 4.0 * y * (1.0 - y) * side;
        clamp01(y)
    }
}

/// The curve as a table with linear interpolation, never falling.
struct Lut([f32; 257]);

impl Lut {
    fn new(r: &Recipe) -> Self {
        let mut t = [0.0f32; 257];
        let mut top = 0.0f32;
        for (i, v) in t.iter_mut().enumerate() {
            top = top.max(r.curve(i as f32 / 256.0));
            *v = top;
        }
        Self(t)
    }
    fn at(&self, l: f32) -> f32 {
        let x = clamp01(l) * 256.0;
        let i = (x as usize).min(255);
        lerp(self.0[i], self.0[i + 1], x - i as f32)
    }
}

pub fn apply(img: &ImageE, p: &Params, ctx: &FilterCtx, stats: Option<&Stats>) -> ImageE {
    let s = p.strength / 50.0;
    let part = |v: f32| s * (1.0 + v / 100.0);
    let (light, color, detail) = (part(p.light), part(p.color), part(p.detail));
    if light <= 0.0 && color <= 0.0 && detail <= 0.0 {
        return img.clone();
    }
    let a = stats
        .and_then(Analysis::from_stats)
        .unwrap_or_else(|| Analysis::of(img));
    let r = Recipe::from(&a)
        .for_type(p.photo_type)
        .scaled(light, color, detail);

    // 1. Colour cast: shifts nearly neutral colours back, strong colours less.
    let mut cur = if r.cast > 0.01 {
        let c = a.cast.map(|v| v * r.cast);
        map_image(img, |q| {
            let [l, a, b] = oklab(q);
            let k = 1.0 - smooth(0.05, 0.25, sqrtf(a * a + b * b));
            fit(from_oklab([l, a - k * c[0], b - k * c[1]]))
        })
    } else {
        img.clone()
    };
    // 2. Haze.
    if r.haze > 0.01 {
        let (clear, _) = haze::apply(&to_linear(&cur), r.haze, Some(a.air), ctx.canvas_short());
        cur = map_image(&to_encoded(&clear), fit);
    }
    // 3. Tone and detail on lightness.
    let (l, mut ab) = split_oklab(&cur);
    let radius = roundf(ctx.radii.px(BASE_RADIUS_PCT, &l)).max(1.0) as usize;
    let base = azo_core::blur::guided_filter(&l, &l, radius, BASE_EPS);
    let lut = Lut::new(&r);
    let mut out = GrayF32::new(l.w, l.h);
    let monochrome = a.chroma < 0.004;
    azo_core::par::for_each_chunk_mut(&mut out.data, |start, chunk| {
        for (j, v) in chunk.iter_mut().enumerate() {
            let (v0, b0) = (l.data[start + j], base.data[start + j]);
            let b1 = lut.at(b0);
            // Details grow with the tone they sit on; less extra in the darkest tones and for the faintest
            // details (noise).
            let follow = (b1 / b0.max(0.05)).clamp(0.7, 1.5);
            let d = v0 - b0;
            let size = d.abs();
            let extra = 1.0 + r.detail * smooth(0.1, 0.4, b0) * smooth(0.004, 0.02, size);
            // On skin, pores and noise are not strengthened at all, only real edges (eyes, lips, hair).
            let wide = r.skin.max(1.0);
            let fine = r.skin.min(1.0)
                * skin_weight(ab[start + j], b0)
                * (1.0 - smooth(0.04 * wide, 0.10 * wide, size));
            let gain = lerp(follow * extra, (follow * extra).min(0.95), fine);
            *v = clamp01(b1 + d * gain);
        }
    });
    // 4. Colour.
    if !monochrome {
        azo_core::par::for_each_chunk_mut(&mut ab, |start, chunk| {
            for (j, c) in chunk.iter_mut().enumerate() {
                let (l0, l1) = (l.data[start + j], out.data[start + j]);
                let k = chroma_gain(&r, *c, l0, l1);
                *c = c.map(|v| v * k);
            }
        });
        if r.sky > 0.0 {
            azo_core::par::for_each_chunk_mut(&mut out.data, |start, chunk| {
                for (j, v) in chunk.iter_mut().enumerate() {
                    *v -= 0.05 * r.sky * sky_weight(ab[start + j], base.data[start + j]);
                }
            });
        }
    }
    compose(&cur, &out, &ab)
}

/// Skin-coloured, pale to dark. Sand, wood and stone can match too, so it only guards fine texture.
fn skin_weight(ab: [f32; 2], l: f32) -> f32 {
    let (c, h) = chroma_hue(ab[0], ab[1]);
    hue_window(h, 50.0, 60.0, 25.0)
        * smooth(0.008, 0.025, c)
        * (1.0 - smooth(0.13, 0.18, c))
        * smooth(0.25, 0.4, l)
}

/// Blue and light: sky (and bright water).
fn sky_weight(ab: [f32; 2], l: f32) -> f32 {
    let (c, h) = chroma_hue(ab[0], ab[1]);
    hue_window(h, 250.0, 40.0, 20.0) * smooth(0.03, 0.08, c) * smooth(0.45, 0.65, l)
}

/// Factor for a pixel's chroma: follows the lightness change, lifts weak colours most, skin little, greys
/// not at all.
fn chroma_gain(r: &Recipe, ab: [f32; 2], l0: f32, l1: f32) -> f32 {
    let (c, h) = chroma_hue(ab[0], ab[1]);
    // Brighter colours keep their depth, but lamps and bright clouds must not turn yellow or blue.
    let follow = (l1 / l0.max(0.05)).clamp(0.85, lerp(1.25, 1.0, smooth(0.75, 0.95, l1)));
    let weak = 1.0 - smooth(0.06, 0.22, c);
    let coloured = smooth(0.004, 0.025, c);
    // Skin turns orange, grass neon and sky electric quickly.
    // Pale skin reaches further into yellow (around the eyes) than colourful things of that hue.
    let skin = (0.6 * hue_window(h, 50.0, 30.0, 15.0)).max(
        0.75 * r.skin.min(1.0) * hue_window(h, 70.0, 60.0, 20.0) * (1.0 - smooth(0.05, 0.09, c)),
    );
    let care = (1.0 - skin)
        * (1.0 - 0.45 * hue_window(h, 130.0, 40.0, 20.0))
        * (1.0 - 0.6 * hue_window(h, 250.0, 40.0, 20.0));
    let glare = 1.0 - smooth(0.8, 0.97, l1);
    follow * (1.0 + r.vibrance * weak * coloured * care * glare)
}

pub fn measure(img: &ImageE, p: &Params, _ctx: &FilterCtx) -> Option<Stats> {
    (p.strength > 0.0).then(|| Analysis::of(img).to_stats())
}

/// Haze removal (see `haze::reach_pct`) plus the base filter (both sides).
pub fn reach_pct(p: &Params) -> f32 {
    if p.strength > 0.0 {
        6.7 + 2.0 * BASE_RADIUS_PCT
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::*;
    use crate::registry::{FilterKind, FilterParams};
    use crate::space::luma;

    /// A scene with texture, sky and ground: `lo..hi` is its range of brightness, `sat` its colourfulness.
    fn scene(lo: f32, hi: f32, sat: f32) -> ImageE {
        let (w, h) = (160u32, 120u32);
        let mut img = ImageF32::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let t = ((x * 7 + y * 13) % 29) as f32 / 28.0;
                let (c, v) = if y < 45 {
                    ([0.75, 0.9, 1.2], 0.75 + 0.1 * t)
                } else {
                    ([0.95, 1.1, 0.6], 0.6 * t + 0.25 * x as f32 / w as f32)
                };
                img.data[(y * w + x) as usize] =
                    c.map(|c| clamp01(lo + (hi - lo) * v * (1.0 + sat * (c - 1.0))));
            }
        }
        img
    }

    fn enhance(img: &ImageE, strength: f32) -> ImageE {
        let p = Params {
            strength,
            ..Params::default()
        };
        run(&FilterParams::AutoEnhance(p), img)
    }

    /// Mean and standard deviation of the luma.
    fn tone(img: &ImageE) -> (f32, f32) {
        let m = mean(img, 3);
        let v = img.data.iter().map(|p| (luma(*p) - m) * (luma(*p) - m));
        (m, sqrtf(v.sum::<f32>() / img.data.len() as f32))
    }

    #[test]
    fn zero_is_identity() {
        let img = photo(40, 30);
        assert_eq!(enhance(&img, 0.0), img);
    }

    #[test]
    fn looks_stay_in_range() {
        check_looks_on_extremes(FilterKind::AutoEnhance);
    }

    /// The point of the filter: a flat photo gains more contrast than a punchy one.
    #[test]
    fn flat_photos_get_more_than_punchy_ones() {
        let gain = |img: &ImageE| tone(&enhance(img, 50.0)).1 / tone(img).1;
        let (flat, punchy) = (gain(&scene(0.35, 0.7, 0.3)), gain(&scene(0.0, 1.1, 1.0)));
        assert!(flat > 1.2, "flat photo: contrast x {flat}");
        assert!(flat > punchy + 0.15, "flat {flat}, punchy {punchy}");
        assert!((0.85..1.25).contains(&punchy), "punchy photo: {punchy}");
    }

    #[test]
    fn dark_days_get_brighter_but_nights_stay_dark() {
        let day = scene(0.02, 0.5, 0.5);
        assert!(tone(&enhance(&day, 50.0)).0 > tone(&day).0 + 0.02);
        let night = scene(0.0, 0.12, 0.5);
        assert!(tone(&enhance(&night, 50.0)).0 < 0.2);
    }

    /// Black-and-white photos stay black and white.
    #[test]
    fn grey_stays_grey() {
        let mut img = scene(0.2, 0.8, 0.0);
        for p in &mut img.data {
            *p = [luma(*p); 3];
        }
        for p in &enhance(&img, 100.0).data {
            let hi = p.iter().fold(0.0f32, |a, b| a.max(*b));
            let lo = p.iter().fold(1.0f32, |a, b| a.min(*b));
            assert!(hi - lo < 2e-3, "{p:?}");
        }
    }

    /// Fine texture on skin is not strengthened; the same texture on a blue-green wall is.
    #[test]
    fn skin_stays_smooth() {
        let texture = |c: [f32; 3]| {
            let mut img = flat(300, 200, c);
            for (i, p) in img.data.iter_mut().enumerate() {
                let n = if (i * 7919) % 5 < 2 { 0.03 } else { -0.02 };
                // The lower half runs from black to white, or the photo would count as hazy.
                *p = if i < 300 * 100 {
                    p.map(|v| v + n)
                } else {
                    [(i % 300) as f32 / 299.0; 3]
                };
            }
            let out = enhance(&img, 50.0);
            let rough = |im: &ImageE| -> f32 {
                let w = im.data[..300 * 90].windows(2);
                w.map(|w| (luma(w[1]) - luma(w[0])).abs()).sum()
            };
            rough(&out) / rough(&img)
        };
        let (skin, wall) = (texture([0.72, 0.56, 0.48]), texture([0.48, 0.62, 0.64]));
        assert!(skin < 1.05, "skin: texture x {skin}");
        assert!(wall > skin + 0.15, "wall {wall}, skin {skin}");
    }

    /// The menu does what it says: most contrast for landscapes, least for portraits.
    #[test]
    fn photo_types_differ_in_the_right_order() {
        let img = scene(0.3, 0.7, 0.6);
        let contrast = |photo_type| {
            let p = Params {
                photo_type,
                ..Params::default()
            };
            tone(&run(&FilterParams::AutoEnhance(p), &img)).1
        };
        let [g, l, p] = [
            PhotoType::General,
            PhotoType::Landscape,
            PhotoType::Portrait,
        ]
        .map(contrast);
        assert!(l > g && g > p && p > tone(&img).1, "{l} {g} {p}");
    }

    /// Lighter stays lighter, for every strength.
    #[test]
    fn the_curve_never_falls() {
        for (lo, hi) in [(0.0, 1.1), (0.35, 0.7), (0.0, 0.12), (0.6, 1.0)] {
            let r = Recipe::from(&Analysis::of(&scene(lo, hi, 0.5)));
            for s in [0.5, 1.0, 2.0, 4.0] {
                let r = r.scaled(s, s, s);
                let mut last = 0.0;
                for i in 0..=200 {
                    let y = r.curve(i as f32 / 200.0);
                    assert!(y >= last - 1e-4, "{lo}..{hi} x{s} at {i}: {y} < {last}");
                    last = y;
                }
            }
        }
    }

    #[test]
    fn measurements_survive_storage() {
        let a = Analysis::of(&photo(60, 40));
        assert_eq!(Analysis::from_stats(&a.to_stats()), Some(a));
        assert_eq!(Analysis::from_stats(&Stats::one(1.0)), None);
    }

    /// The preview size does not change the decision.
    #[test]
    fn small_and_large_copies_agree() {
        let big = crate::filters::blur_rgb(&scene(0.2, 0.8, 0.6), 1.0, Default::default());
        let mut double = ImageF32::new(big.w * 8, big.h * 8);
        for (i, p) in double.data.iter_mut().enumerate() {
            let (x, y) = (i as u32 % (big.w * 8), i as u32 / (big.w * 8));
            *p = big.data[(y / 8 * big.w + x / 8) as usize];
        }
        let (a, b) = (
            Recipe::from(&Analysis::of(&big)),
            Recipe::from(&Analysis::of(&double)),
        );
        for l in [0.2, 0.5, 0.8] {
            assert!((a.curve(l) - b.curve(l)).abs() < 0.01);
        }
        assert!((a.vibrance - b.vibrance).abs() < 0.02);
    }
}
