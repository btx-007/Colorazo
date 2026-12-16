//! End-to-end checks of `colorazo-cli apply` (BUILD_PLAN §12 phase 1).

use azo_io::{SaveOptions, Transfer};
use colorazo_core::ImageF32;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("colorazo-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// A noisy image whose values are exact code values of `max` (255 or 65535).
fn coded_image(w: u32, h: u32, max: u32) -> ImageF32 {
    let mut img = ImageF32::new(w, h);
    let mut state = 0x1234_5678u32;
    for p in &mut img.data {
        for c in p.iter_mut() {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *c = (state % (max + 1)) as f32 / max as f32;
        }
    }
    img
}

fn cli(args: &[&str]) -> std::process::Output {
    let out = Command::new(env!("CARGO_BIN_EXE_colorazo-cli"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn save(path: &Path, img: &ImageF32, depth: u8) {
    let opt = SaveOptions {
        bit_depth: depth,
        transfer: Transfer::Encoded,
        ..Default::default()
    };
    azo_io::save(path, img, opt).unwrap();
}

/// The empty stack leaves 8- and 16-bit images bit-identical, in TIFF and PNG.
#[test]
fn empty_stack_is_bit_identical() {
    for (depth, max) in [(8u8, 255u32), (16, 65535)] {
        for ext in ["tif", "png"] {
            let src = coded_image(37, 23, max);
            let a = tmp(&format!("in{depth}.{ext}"));
            let b = tmp(&format!("out{depth}.{ext}"));
            save(&a, &src, depth);
            cli(&[
                "apply",
                "--in",
                a.to_str().unwrap(),
                "--out",
                b.to_str().unwrap(),
            ]);
            let back = azo_io::load_with(&b, Transfer::Encoded).unwrap();
            assert_eq!(back.bit_depth, depth, "{ext}");
            assert_eq!(back.image, src, "{depth}-bit {ext}");
        }
    }
}

#[test]
fn settings_file_and_list() {
    let src = coded_image(40, 30, 255);
    let a = tmp("s_in.png");
    let b = tmp("s_out.png");
    save(&a, &src, 8);
    let mut s = colorazo_core::Settings::default();
    s.add_look(colorazo_core::FilterKind::Global, 1).unwrap();
    let json = tmp("s.json");
    std::fs::write(&json, s.to_json()).unwrap();
    cli(&[
        "apply",
        "--in",
        a.to_str().unwrap(),
        "--out",
        b.to_str().unwrap(),
        "--settings",
        json.to_str().unwrap(),
    ]);
    let back = azo_io::load_with(&b, Transfer::Encoded).unwrap();
    assert_ne!(back.image, src);
    let list = String::from_utf8(cli(&["list"]).stdout).unwrap();
    assert!(list.contains("000 Neutral"));
    assert!(list.contains("global (Global Adjustments)"));
}
