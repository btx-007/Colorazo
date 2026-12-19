//! Background renderer (BUILD_PLAN §5.1, §9).
//!
//! The UI sends jobs; the worker keeps only the newest job of each kind and handles them in priority
//! order: preview → sample → 1:1 detail tile → thumbnails. Previews and tiles of an older generation are
//! dropped. Thumbnails (presets, looks, Last Edits) queue up in order and are rendered one at a time, so a
//! preview never waits for more than one of them.
//!
//! Each preview size (the 1600 px proxy, and the small proxy used while a slider is dragged) keeps its
//! own stack cache (`colorazo_core::cache`): dragging a slider of filter k restarts from the cached
//! output of filter k − 1. All pixel math is in `colorazo-core`.

use colorazo_core::cache::StackCache;
use colorazo_core::render::{crop, render_cached, render_region, RenderCtx};
use colorazo_core::space::{lin3, luma, oklab};
use colorazo_core::{ImageE, Region, Settings};
use crossbeam_channel::{Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

/// Long edge of the preview proxy (also where whole-image measurements are made).
pub const PROXY_LONG_EDGE: u32 = 1600;
/// Long edge of the smaller proxy used while a slider is dragged.
pub const SMALL_LONG_EDGE: u32 = 800;
/// Long edge of the thumbnails in the left panel.
pub const THUMB_LONG_EDGE: u32 = 240;

/// An 8-bit RGB display image.
#[derive(Clone)]
pub struct Display {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
}

impl Display {
    pub fn of(img: &ImageE) -> Self {
        let mut pixels = Vec::with_capacity(img.data.len() * 3);
        for p in &img.data {
            for c in p {
                pixels.push((c.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        Self {
            w: img.w as usize,
            h: img.h as usize,
            pixels,
        }
    }

    pub fn color_image(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgb([self.w, self.h], &self.pixels)
    }
}

/// 256-bin histograms of the displayed image (luma of the encoded values, and R, G, B).
#[derive(Clone, Default)]
pub struct Histogram {
    pub l: Vec<u32>,
    pub r: Vec<u32>,
    pub g: Vec<u32>,
    pub b: Vec<u32>,
}

impl Histogram {
    pub fn of(d: &Display) -> Self {
        let mut h = Histogram {
            l: vec![0; 256],
            r: vec![0; 256],
            g: vec![0; 256],
            b: vec![0; 256],
        };
        for p in d.pixels.as_chunks::<3>().0 {
            h.r[p[0] as usize] += 1;
            h.g[p[1] as usize] += 1;
            h.b[p[2] as usize] += 1;
            let y = 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32;
            h.l[(y.round() as usize).min(255)] += 1;
        }
        h
    }
}

/// The open image and its proxies.
pub struct Source {
    /// Changes whenever a new image is loaded (invalidates caches).
    pub image_id: u64,
    pub full: Arc<ImageE>,
    pub proxy: Arc<ImageE>,
    /// Smaller proxy used while a slider is dragged.
    pub small: Arc<ImageE>,
    /// Thumbnail-sized copy.
    pub thumb: Arc<ImageE>,
}

impl Source {
    pub fn new(image_id: u64, full: Arc<ImageE>) -> Self {
        let proxy = Arc::new(full.downscale_to(PROXY_LONG_EDGE));
        let small = Arc::new(full.downscale_to(SMALL_LONG_EDGE));
        let thumb = Arc::new(small.downscale_to(THUMB_LONG_EDGE));
        Self {
            image_id,
            full,
            proxy,
            small,
            thumb,
        }
    }
}

/// What a colour picker measures (BUILD_PLAN §9 "Pickers").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SampleKind {
    /// Mean linear RGB (White Balance).
    LinearRgb,
    /// Mean Oklab (a, b).
    OklabAb,
}

pub enum Job {
    Preview {
        generation: u64,
        src: Arc<Source>,
        settings: Settings,
        /// Render on the small proxy (while dragging).
        small: bool,
    },
    /// The mean colour around `at` (full-resolution pixels) of the image as filter `before` of the stack
    /// sees it (the output of the filters above it).
    Sample {
        src: Arc<Source>,
        settings: Settings,
        before: usize,
        at: [f32; 2],
        /// Radius in full-resolution pixels.
        radius: f32,
        kind: SampleKind,
        /// Which filter (uid) and setting key the value goes to.
        target: (u32, &'static str),
    },
    /// Sharp 1:1 detail of a region of the full image.
    Tile {
        generation: u64,
        src: Arc<Source>,
        settings: Settings,
        region: Region,
        /// Shrink the finished render to this long edge (the full-screen preview shows more pixels than
        /// the screen has). `None` = keep 1:1.
        max_side: Option<u32>,
    },
    /// A left-panel thumbnail; `key` comes back unchanged.
    Thumb {
        src: Arc<Source>,
        key: String,
        settings: Settings,
    },
}

pub enum Done {
    Preview {
        generation: u64,
        image: Display,
        histogram: Histogram,
        small: bool,
        millis: f64,
    },
    Sample {
        target: (u32, &'static str),
        value: Vec<f32>,
    },
    Tile {
        generation: u64,
        region: Region,
        after: Display,
        /// The same region of the original.
        before: Display,
    },
    Thumb {
        image_id: u64,
        key: String,
        image: Display,
    },
}

/// One preview size: its stack cache and measurements.
struct Lane {
    image_id: u64,
    cache: StackCache,
    ctx: Option<RenderCtx>,
}

impl Lane {
    fn new() -> Self {
        Self {
            image_id: u64::MAX,
            cache: StackCache::default(),
            ctx: None,
        }
    }

    /// Renders `img` (a proxy of `src`) with the stack cache.
    fn render(&mut self, src: &Source, img: &ImageE, s: &Settings) -> ImageE {
        if self.image_id != src.image_id {
            self.image_id = src.image_id;
            self.cache.clear();
            self.ctx = None;
        }
        let ctx = self
            .ctx
            .get_or_insert_with(|| RenderCtx::proxy(img.w, src.full.w));
        render_cached(img, src.image_id, s, ctx, &mut self.cache)
    }
}

struct Worker {
    proxy: Lane,
    small: Lane,
    thumb: Lane,
    latest_generation: u64,
}

impl Worker {
    fn new() -> Self {
        Self {
            proxy: Lane::new(),
            small: Lane::new(),
            thumb: Lane::new(),
            latest_generation: 0,
        }
    }

    fn preview(&mut self, generation: u64, src: &Source, s: &Settings, small: bool) -> Done {
        let t = Instant::now();
        let out = if small {
            self.small.render(src, &src.small, s)
        } else {
            self.proxy.render(src, &src.proxy, s)
        };
        let image = Display::of(&out);
        let histogram = Histogram::of(&image);
        Done::Preview {
            generation,
            image,
            histogram,
            small,
            millis: t.elapsed().as_secs_f64() * 1e3,
        }
    }

    fn sample(
        &mut self,
        src: &Source,
        s: &Settings,
        before: usize,
        at: [f32; 2],
        radius: f32,
        kind: SampleKind,
    ) -> Vec<f32> {
        let mut prefix = s.clone();
        prefix.stack.truncate(before);
        let img = self.proxy.render(src, &src.proxy, &prefix);
        sample_mean(&img, src.full.w, at, radius, kind)
    }

    /// A thumbnail. Its lane keeps its own stack cache, so the looks of one filter (the current stack
    /// plus that filter) share the work of the stack above.
    fn thumb(&mut self, src: &Source, s: &Settings) -> Display {
        Display::of(&self.thumb.render(src, &src.thumb, s))
    }

    /// A region of the full image, after and before, shrunk to `max_side` if it is larger.
    fn tile(
        &mut self,
        src: &Source,
        s: &Settings,
        region: Region,
        max_side: Option<u32>,
    ) -> (Display, Display) {
        // Measurements come from the proxy render of the same settings.
        self.proxy.render(src, &src.proxy, s);
        let measured = self
            .proxy
            .ctx
            .clone()
            .unwrap_or_else(|| RenderCtx::proxy(src.proxy.w, src.full.w));
        let show = |img: ImageE| match max_side {
            Some(m) if img.w.max(img.h) > m => Display::of(&img.downscale_to(m)),
            _ => Display::of(&img),
        };
        (
            show(render_region(&src.full, s, &measured, region)),
            show(crop(&src.full, region)),
        )
    }
}

/// Mean colour of `img` (a proxy of an image `full_w` pixels wide) in a circle around `at`
/// (full-resolution pixels).
pub fn sample_mean(
    img: &ImageE,
    full_w: u32,
    at: [f32; 2],
    radius: f32,
    kind: SampleKind,
) -> Vec<f32> {
    let k = img.w as f32 / full_w.max(1) as f32;
    let (cx, cy, r) = (at[0] * k, at[1] * k, (radius * k).max(0.5));
    let mut sum = [0.0f64; 3];
    let mut n = 0u32;
    let (x0, x1) = ((cx - r).floor().max(0.0) as u32, (cx + r).ceil() as u32);
    let (y0, y1) = ((cy - r).floor().max(0.0) as u32, (cy + r).ceil() as u32);
    for y in y0..=y1.min(img.h.saturating_sub(1)) {
        for x in x0..=x1.min(img.w.saturating_sub(1)) {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if dx * dx + dy * dy > r * r && n > 0 {
                continue;
            }
            let p = img.data[(y * img.w + x) as usize];
            let v = match kind {
                SampleKind::LinearRgb => lin3(p),
                SampleKind::OklabAb => oklab(p),
            };
            for c in 0..3 {
                sum[c] += v[c] as f64;
            }
            n += 1;
        }
    }
    let m = sum.map(|v| (v / n.max(1) as f64) as f32);
    match kind {
        SampleKind::LinearRgb => m.to_vec(),
        SampleKind::OklabAb => vec![m[1], m[2]],
    }
}

/// Mean luminance of an encoded pixel list (for tests and the info line).
#[allow(dead_code)]
pub fn mean_luma(img: &ImageE) -> f32 {
    img.data.iter().map(|p| luma(lin3(*p))).sum::<f32>() / img.data.len().max(1) as f32
}

/// The newest queued job of each kind.
#[derive(Default)]
struct Queue {
    preview: Option<Job>,
    sample: Option<Job>,
    tile: Option<Job>,
    thumbs: std::collections::VecDeque<Job>,
}

impl Queue {
    fn put(&mut self, job: Job) {
        match &job {
            Job::Preview { .. } => self.preview = Some(job),
            Job::Sample { .. } => self.sample = Some(job),
            Job::Tile { .. } => self.tile = Some(job),
            Job::Thumb { src, .. } => {
                // Thumbnails of an image that is no longer open are dropped.
                let id = src.image_id;
                self.thumbs
                    .retain(|j| matches!(j, Job::Thumb { src, .. } if src.image_id == id));
                self.thumbs.push_back(job);
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.preview.is_none()
            && self.sample.is_none()
            && self.tile.is_none()
            && self.thumbs.is_empty()
    }

    fn next(&mut self) -> Option<Job> {
        self.preview
            .take()
            .or_else(|| self.sample.take())
            .or_else(|| self.tile.take())
            .or_else(|| self.thumbs.pop_front())
    }
}

/// Starts the worker thread. `on_done` is called after each result is sent (to wake the UI).
pub fn spawn(on_done: impl Fn() + Send + 'static) -> (Sender<Job>, Receiver<Done>) {
    let (job_tx, job_rx) = crossbeam_channel::unbounded::<Job>();
    let (done_tx, done_rx) = crossbeam_channel::unbounded::<Done>();
    std::thread::Builder::new()
        .name("colorazo-render".into())
        .spawn(move || {
            let mut w = Worker::new();
            let mut q = Queue::default();
            loop {
                if q.is_empty() {
                    match job_rx.recv() {
                        Ok(j) => q.put(j),
                        Err(_) => return,
                    }
                }
                while let Ok(j) = job_rx.try_recv() {
                    q.put(j);
                }
                let done = match q.next() {
                    Some(Job::Preview {
                        generation,
                        src,
                        settings,
                        small,
                    }) => {
                        if generation < w.latest_generation {
                            continue;
                        }
                        w.latest_generation = generation;
                        w.preview(generation, &src, &settings, small)
                    }
                    Some(Job::Sample {
                        src,
                        settings,
                        before,
                        at,
                        radius,
                        kind,
                        target,
                    }) => Done::Sample {
                        target,
                        value: w.sample(&src, &settings, before, at, radius, kind),
                    },
                    Some(Job::Tile {
                        generation,
                        src,
                        settings,
                        region,
                        max_side,
                    }) => {
                        if generation < w.latest_generation {
                            continue;
                        }
                        let (after, before) = w.tile(&src, &settings, region, max_side);
                        Done::Tile {
                            generation,
                            region,
                            after,
                            before,
                        }
                    }
                    Some(Job::Thumb { src, key, settings }) => Done::Thumb {
                        image_id: src.image_id,
                        key,
                        image: w.thumb(&src, &settings),
                    },
                    None => continue,
                };
                if done_tx.send(done).is_err() {
                    return;
                }
                on_done();
            }
        })
        .expect("cannot start render thread");
    (job_tx, done_rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use colorazo_core::FilterKind;

    fn source(w: u32, h: u32) -> Source {
        let mut img = ImageE::new(w, h);
        for (i, p) in img.data.iter_mut().enumerate() {
            let v = (i as u32 % w) as f32 / (w - 1) as f32;
            *p = [v, 1.0 - v, 0.5];
        }
        Source::new(1, Arc::new(img))
    }

    fn pixels(d: Done) -> Vec<u8> {
        match d {
            Done::Preview { image, .. } => image.pixels,
            _ => unreachable!(),
        }
    }

    /// A cached render after a change in the last filter equals a fresh render.
    #[test]
    fn cached_and_fresh_previews_agree() {
        let src = source(96, 64);
        let mut s = Settings::default();
        s.add(FilterKind::Global).unwrap();
        s.add(FilterKind::Vignette).unwrap();
        let mut w = Worker::new();
        let first = pixels(w.preview(1, &src, &s, false));
        let mut v = s.stack[1].params.to_value();
        v["amount"] = serde_json::json!(-80.0);
        s.stack[1].params = FilterKind::Vignette.parse_params(v).unwrap();
        let cached = pixels(w.preview(2, &src, &s, false));
        let fresh = pixels(Worker::new().preview(3, &src, &s, false));
        assert_eq!(cached, fresh);
        assert_ne!(first, cached);
    }

    #[test]
    fn sample_of_a_flat_image_is_its_colour() {
        let mut img = ImageE::new(20, 10);
        img.data.fill([0.2, 0.4, 0.6]);
        let v = sample_mean(&img, 40, [20.0, 10.0], 4.0, SampleKind::LinearRgb);
        for (a, b) in v.iter().zip(lin3([0.2, 0.4, 0.6])) {
            assert!((a - b).abs() < 1e-6);
        }
    }

    /// Thumbnails queue in order and a preview jumps ahead of them.
    #[test]
    fn preview_jumps_the_thumbnail_queue() {
        let src = Arc::new(source(40, 30));
        let mut q = Queue::default();
        for k in ["a", "b"] {
            q.put(Job::Thumb {
                src: src.clone(),
                key: k.into(),
                settings: Settings::default(),
            });
        }
        q.put(Job::Preview {
            generation: 1,
            src: src.clone(),
            settings: Settings::default(),
            small: false,
        });
        assert!(matches!(q.next(), Some(Job::Preview { .. })));
        assert!(matches!(q.next(), Some(Job::Thumb { key, .. }) if key == "a"));
        // A thumbnail of another image drops the queued ones of the old image.
        let other = Arc::new(Source::new(2, src.full.clone()));
        q.put(Job::Thumb {
            src: other,
            key: "c".into(),
            settings: Settings::default(),
        });
        assert!(matches!(q.next(), Some(Job::Thumb { key, .. }) if key == "c"));
        assert!(q.is_empty());
    }

    /// The full-screen preview: the whole photo rendered at full size, then shrunk to the screen.
    #[test]
    fn tiles_shrink_to_the_screen() {
        let src = source(96, 64);
        let mut s = Settings::default();
        s.add(FilterKind::Vignette).unwrap();
        let all = Region {
            x: 0,
            y: 0,
            w: 96,
            h: 64,
        };
        let mut w = Worker::new();
        let (a, b) = w.tile(&src, &s, all, None);
        assert_eq!([a.w, a.h, b.w, b.h], [96, 64, 96, 64]);
        let (a, b) = w.tile(&src, &s, all, Some(48));
        assert_eq!([a.w, a.h, b.w, b.h], [48, 32, 48, 32]);
        // Never enlarged.
        assert_eq!(w.tile(&src, &s, all, Some(500)).0.w, 96);
    }

    /// The pipette of filter k sees the output of the filters above it, not its own result.
    #[test]
    fn sample_sees_the_filters_above() {
        let src = source(40, 30);
        let mut s = Settings::default();
        s.add_look(FilterKind::Night, 0).unwrap();
        s.add(FilterKind::WhiteBalance).unwrap();
        let mut w = Worker::new();
        let raw = w.sample(&src, &s, 0, [20.0, 15.0], 3.0, SampleKind::LinearRgb);
        let above = w.sample(&src, &s, 1, [20.0, 15.0], 3.0, SampleKind::LinearRgb);
        assert_ne!(raw, above);
    }
}
