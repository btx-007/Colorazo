//! `colorazo-cli`: headless Colorazo.
//!
//! ```text
//! colorazo-cli apply --in a.tif --out b.tif [--preset "014 Teal & Orange"] [--settings s.json]
//!                    [--depth 8|16] [--quality 90]
//!                    [--lite [--strength 100] [--saturation 0] [--warmth 0] [--contrast 0] [--dodge-burn 0]]
//! colorazo-cli list                      # filters with their looks, and the built-in presets
//! ```
//!
//! Images are read and written in Colorazo's working space (sRGB-encoded values), so with the empty stack
//! (preset 000 Neutral, the default) the output has exactly the input's pixel values.
//!
//! `--lite` renders exactly what the PhotoCraft filter plug-in produces (`colorazo_core::lite`): only the
//! plug-in-safe presets, capped blurs, and the plug-in's sliders.

use anyhow::{bail, Context, Result};
use azo_io::{SaveOptions, Transfer};
use clap::{Parser, Subcommand};
use colorazo_core::lite::{self, LiteParams};
use colorazo_core::presets::builtin::{self, PRESETS};
use colorazo_core::{render_via_proxy, FilterKind, Settings};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// mimalloc keeps freed memory mapped, so the many full-size images a render makes are cheap to allocate.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Long edge of the proxy on which whole-image measurements are made (as the app's preview).
const PROXY_LONG_EDGE: u32 = 1600;

#[derive(Parser)]
#[command(
    name = "colorazo-cli",
    version,
    about = "Headless Colorazo colour effects"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Applies a preset or a settings file to an image.
    Apply {
        #[arg(long = "in")]
        input: PathBuf,
        #[arg(long = "out")]
        output: PathBuf,
        /// Built-in preset: number, name or both ("014", "Teal & Orange", "014 Teal & Orange").
        /// Default: 000 Neutral (the image unchanged).
        #[arg(long)]
        preset: Option<String>,
        /// Settings JSON file (as the app writes it). Replaces --preset.
        #[arg(long)]
        settings: Option<PathBuf>,
        /// Output bits per channel (8 or 16). Default: the input's.
        #[arg(long)]
        depth: Option<u8>,
        /// JPEG quality 1..100.
        #[arg(long, default_value_t = 90)]
        quality: u8,
        /// Render as the PhotoCraft filter plug-in does (needs --preset; not with --settings).
        #[arg(long)]
        lite: bool,
        /// Plug-in slider: strength of the effect, 0..100 (with --lite).
        #[arg(long, default_value_t = 100.0, requires = "lite")]
        strength: f32,
        /// Plug-in slider: saturation, −100..100 (with --lite).
        #[arg(
            long,
            default_value_t = 0.0,
            requires = "lite",
            allow_hyphen_values = true
        )]
        saturation: f32,
        /// Plug-in slider: warmth, −100..100 (with --lite).
        #[arg(
            long,
            default_value_t = 0.0,
            requires = "lite",
            allow_hyphen_values = true
        )]
        warmth: f32,
        /// Plug-in slider: contrast, −100..100 (with --lite).
        #[arg(
            long,
            default_value_t = 0.0,
            requires = "lite",
            allow_hyphen_values = true
        )]
        contrast: f32,
        /// Plug-in slider: Dodge & Burn strength, 0..100, 0 = off (with --lite).
        #[arg(long, default_value_t = 0.0, requires = "lite")]
        dodge_burn: f32,
    },
    /// Lists the filters with their looks, and the built-in presets.
    List,
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Apply {
            input,
            output,
            preset,
            settings,
            depth,
            quality,
            lite,
            strength,
            saturation,
            warmth,
            contrast,
            dodge_burn,
        } => {
            let lite = lite
                .then(|| -> Result<LiteParams> {
                    if settings.is_some() {
                        bail!("--lite works with --preset, not --settings");
                    }
                    Ok(LiteParams {
                        look: preset.clone().unwrap_or_else(|| PRESETS[0].label()),
                        strength,
                        saturation,
                        warmth,
                        contrast,
                        dodge_burn,
                    })
                })
                .transpose()?;
            apply(
                &input,
                &output,
                preset.as_deref(),
                settings.as_deref(),
                lite.as_ref(),
                depth,
                quality,
            )
        }
        Cmd::List => {
            list();
            Ok(())
        }
    }
}

/// The settings from `--settings` or `--preset` (default: Neutral).
fn settings_from(preset: Option<&str>, file: Option<&Path>) -> Result<Settings> {
    if let Some(path) = file {
        let json = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let (s, dropped) = Settings::from_json(&json)
            .with_context(|| format!("{} is not a valid settings file", path.display()))?;
        for kind in dropped {
            eprintln!("warning: filter \"{kind}\" is unknown to this version and was left out");
        }
        return Ok(s);
    }
    let Some(q) = preset else {
        return Ok(Settings::default());
    };
    let Some(p) = builtin::find(q) else {
        bail!("no built-in preset \"{q}\" (see `colorazo-cli list`)");
    };
    p.build()
        .map_err(|e| anyhow::anyhow!("preset {} cannot be used yet: {e}", p.label()))
}

fn apply(
    input: &Path,
    output: &Path,
    preset: Option<&str>,
    settings: Option<&Path>,
    lite: Option<&LiteParams>,
    depth: Option<u8>,
    quality: u8,
) -> Result<()> {
    let s = match lite {
        Some(p) => p
            .settings()
            .map_err(|e| anyhow::anyhow!("--lite: {e} (see `colorazo-cli list`)"))?,
        None => settings_from(preset, settings)?,
    };
    let t0 = Instant::now();
    let src = azo_io::load_with(input, Transfer::Encoded)?;
    let t1 = Instant::now();
    let out = match lite {
        Some(p) => lite::render_whole(&src.image, p).map_err(|e| anyhow::anyhow!("{e}"))?,
        None => render_via_proxy(&src.image, &s, PROXY_LONG_EDGE),
    };
    let t2 = Instant::now();
    let bit_depth = depth.unwrap_or(if src.bit_depth > 8 { 16 } else { 8 });
    if bit_depth != 8 && bit_depth != 16 {
        bail!("--depth must be 8 or 16");
    }
    azo_io::save_with_meta(
        output,
        &out,
        SaveOptions {
            bit_depth,
            jpeg_quality: quality.clamp(1, 100),
            dpi: None,
            transfer: Transfer::Encoded,
        },
        &src.meta,
    )?;
    eprintln!(
        "{}×{}, {} filter(s): load {:.0} ms, render {:.0} ms, save {:.0} ms → {}",
        src.image.w,
        src.image.h,
        s.stack.len(),
        (t1 - t0).as_secs_f64() * 1e3,
        (t2 - t1).as_secs_f64() * 1e3,
        t2.elapsed().as_secs_f64() * 1e3,
        output.display()
    );
    Ok(())
}

fn list() {
    println!("Filters (id: looks):");
    for k in FilterKind::ALL {
        let info = k.info();
        let looks: Vec<String> = info
            .looks
            .iter()
            .enumerate()
            .map(|(i, l)| format!("{:02} {l}", i + 1))
            .collect();
        println!("  {} ({}): {}", info.id, info.name, looks.join(", "));
    }
    println!("\nBuilt-in presets:");
    for p in PRESETS {
        let state = match p.build() {
            Ok(s) if !lite::settings_are_safe(&s) => "  [not in the PhotoCraft plug-in]".into(),
            Ok(_) => String::new(),
            Err(e) => format!("  [not available yet: {e}]"),
        };
        println!("  {}{state}", p.label());
    }
}
