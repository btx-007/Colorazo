//! The performance targets of BUILD_PLAN §5.1, measured on this machine:
//!
//! * proxy (long side 1600 px), 5 typical filters: ≤ 80 ms;
//! * one change in the last filter, with the stack cache: ≤ 30 ms;
//! * full 24 MP render of the 5-filter stack: ≤ 4 s;
//! * phase 5: dragging a slider of the last of 8 filters on a 24 MP image updates the preview at ≥ 15 fps
//!   (the app renders the small 800 px proxy while dragging, with the stack cache).
//!
//! Run with `cargo run --release -p colorazo-cli --example bench [-- <image>]`. Results go in `docs/tuning.md`.

use azo_io::Transfer;
use colorazo_core::cache::StackCache;
use colorazo_core::presets::builtin::parse_recipe;
use colorazo_core::registry::FilterParams;
use colorazo_core::render::{render, render_cached, render_via_proxy, RenderCtx};
use colorazo_core::space::ImageE;
use std::path::PathBuf;
use std::time::Instant;

/// The same allocator as the CLI and the app.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Five typical filters: a colour grade, detail, vibrance, texture and a vignette.
const STACK: &str =
    "color_grading(01) + detail_boost(01) + vibrance_warmth(01) + texture_contrast(Standard) \
                     + vignette(lens_darken_soft)";

/// Eight filters for the phase 5 check; the last one's slider is dragged.
const STACK8: &str =
    "color_grading(01) + detail_boost(01) + vibrance_warmth(01) + texture_contrast(Standard) \
                      + pure_contrast(01) + haze(01) + grad_nd(01) + vignette(lens_darken_soft)";

/// Nearest-neighbour resize (only the pixel count matters for timing).
fn resize(img: &ImageE, w: u32, h: u32) -> ImageE {
    let mut data = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let sy = (y as u64 * img.h as u64 / h as u64) as u32;
        for x in 0..w {
            let sx = (x as u64 * img.w as u64 / w as u64) as u32;
            data.push(img.data[(sy * img.w + sx) as usize]);
        }
    }
    ImageE { w, h, data }
}

fn median_ms(mut f: impl FnMut(), runs: usize) -> f64 {
    let mut t: Vec<f64> = (0..runs)
        .map(|_| {
            let t0 = Instant::now();
            f();
            t0.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    t.sort_by(f64::total_cmp);
    t[runs / 2]
}

fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../Silverazo/samples/photo/milestone.jpg"));
    let src = azo_io::load_with(&path, Transfer::Encoded)?.image;
    let s = parse_recipe(STACK).map_err(|e| anyhow::anyhow!("{e}"))?;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!("{threads} threads; stack: {STACK}");

    // 1. Proxy, long side 1600.
    let proxy = src.downscale_to(1600);
    let full_w = 6000;
    let ms = median_ms(
        || {
            let mut ctx = RenderCtx::proxy(proxy.w, full_w);
            render(&proxy, &s, &mut ctx);
        },
        7,
    );
    println!(
        "proxy {}×{}, 5 filters: {ms:.0} ms (target ≤ 80)",
        proxy.w, proxy.h
    );

    for f in STACK.split(" + ") {
        let one = parse_recipe(f.trim()).map_err(|e| anyhow::anyhow!("{e}"))?;
        let ms = median_ms(
            || {
                let mut ctx = RenderCtx::proxy(proxy.w, full_w);
                render(&proxy, &one, &mut ctx);
            },
            5,
        );
        println!("  {f}: {ms:.0} ms");
    }

    // 2. One change in the last filter, with the cache.
    let mut cache = StackCache::default();
    let mut ctx = RenderCtx::proxy(proxy.w, full_w);
    render_cached(&proxy, 1, &s, &mut ctx, &mut cache);
    let mut amount = -30.0f32;
    let ms = median_ms(
        || {
            let mut s2 = s.clone();
            if let FilterParams::Vignette(v) = &mut s2.stack[4].params {
                amount -= 1.0;
                v.amount = amount;
            }
            render_cached(&proxy, 1, &s2, &mut ctx, &mut cache);
        },
        7,
    );
    println!("change in the last filter, cached: {ms:.0} ms (target ≤ 30)");

    // 3. Full 24 MP (6000×4000).
    let big = resize(&src, 6000, 4000);
    let ms = median_ms(
        || {
            render_via_proxy(&big, &s, 1600);
        },
        3,
    );
    println!(
        "full 6000×4000, 5 filters: {:.2} s (target ≤ 4)",
        ms / 1000.0
    );

    // 4. Phase 5: drag the last of 8 filters on the 24 MP image (the app's small and normal proxies).
    let s8 = parse_recipe(STACK8).map_err(|e| anyhow::anyhow!("{e}"))?;
    for side in [800, 1600] {
        let px = big.downscale_to(side);
        let mut cache = StackCache::default();
        let mut ctx = RenderCtx::proxy(px.w, big.w);
        render_cached(&px, 2, &s8, &mut ctx, &mut cache);
        let mut amount = -30.0f32;
        let ms = median_ms(
            || {
                let mut s2 = s8.clone();
                if let FilterParams::Vignette(v) = &mut s2.stack[7].params {
                    amount -= 0.5;
                    v.amount = amount;
                }
                render_cached(&px, 2, &s2, &mut ctx, &mut cache);
            },
            9,
        );
        println!(
            "drag last of 8 filters, 24 MP, proxy {}×{}: {ms:.0} ms = {:.0} fps (target ≥ 15)",
            px.w,
            px.h,
            1000.0 / ms
        );
    }
    Ok(())
}
