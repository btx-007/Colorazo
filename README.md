# Colorazo

A colour-effects photo editor written in Rust, with a live preview and a link to the
[PhotoCraft](https://github.com/storytold/photocraft) image editor. Sister app of
[Silverazo](https://github.com/btx-007/Silverazo) (black and white).

Colorazo stacks up to 15 filters on a photo: 66 colour, tone, light, film and effect filters, each with its own
looks, blending mode, opacity and local adjustments (control points, lines, polygons, range masks and AI
selections). 40 built-in presets build whole stacks at once. It runs on its own as a desktop app, or next to
PhotoCraft: press **Ctrl+Alt+C** in PhotoCraft to edit the current image, then **Apply** to get the result back
as a new layer.

> **Status:** phases 0–10 of the build plan are done: engine, editor, PhotoCraft link,
> PhotoCraft filter plug-in and installers. Developed on Windows 11; the macOS and Linux packages are built
> automatically but have not been tried yet.

## Download

Get the latest version from the **[Releases page](https://github.com/btx-007/Colorazo/releases/latest)**:

- **Windows:** download `Colorazo-<version>-x64.msi` and double-click it. It installs for your user only (no
  administrator rights) into `%LOCALAPPDATA%\Programs\Colorazo` and adds Start menu entries for Colorazo and
  "PhotoCraft (Colorazo linked)". It also adds Colorazo to the **Open with** menu of JPEG, PNG and TIFF files
  (it never becomes the default program). A newer MSI replaces the older version; uninstall in Settings › Apps,
  which removes all of the above. Colorazo and Silverazo install side by side and share one linked PhotoCraft.
  The releases are not signed yet, so Windows may say the publisher is unknown: choose **More info › Run
  anyway**. See the [code signing policy](#code-signing-policy).
- **macOS / Linux:** `Colorazo-<version>-macos.zip` and `colorazo-<version>-linux-x64.tar.gz` are built
  automatically but have not been tried yet.

## Privacy

This program will not transfer any information to other networked systems unless specifically requested by the
user or the person installing or operating it.

- **AI masks:** the first time you use Object / Area Selection or Depth Mask, Colorazo asks before it downloads
  the model file (40 MB and 99 MB, Apache-2.0) from a fixed address on [Hugging Face](https://huggingface.co).
  No photo or other data of yours is sent; the file is checked against a fixed SHA-256 before it is used.
  Hugging Face's [privacy policy](https://huggingface.co/privacy) applies to that download. The models are
  shared with Silverazo, so each is downloaded only once.
- **PhotoCraft link:** Colorazo talks to PhotoCraft only on your own computer (127.0.0.1), protected by a token.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org) (once the project is accepted; until then the releases are
unsigned).

Windows installers and the programs inside them are built from this repository by GitHub Actions
([`package.yml`](.github/workflows/package.yml)) and signed only for releases (version tags), after a
maintainer approves each signing request.

| Role | Members |
|---|---|
| Committers and reviewers | [btx-007](https://github.com/btx-007) |
| Approvers | [btx-007](https://github.com/btx-007) |

Changes from anyone else (pull requests) are reviewed by a committer before they are merged. The privacy
statement for the signed programs is in [Privacy](#privacy) above.

## Features

- **Filters:** 66 filters with 3–8 looks each: colour balance and grading, contrast and detail tools, light
  (sunlight, reflector, center light), softness and glow, fog, film looks and grain, black and white, toners,
  vignettes, graduated filters, borders, Auto Enhance (one slider that gives a photo what it lacks), Dodge & Burn and Light Shaping (both shared with Silverazo) and more.
- **Stack:** up to 15 filters in any order, the same filter several times, 14 blending modes, opacity per filter.
- **Local adjustments** on every filter: control points, lines and polygons, luminosity and colour masks,
  imported masks, and AI selections (object, area, depth).
- **Editor:** live preview, split and side-by-side compare, histogram, history, presets with your own
  categories, favourite filters and looks, Last Edits, several open images.
- **Files:** JPEG, PNG and TIFF (8/16-bit) in and out, ICC profiles and EXIF kept, Quick Export, and
  **Save and edit later**: a TIFF that also keeps the original and all settings.
- **PhotoCraft link:** global hotkey Ctrl+Alt+C, Apply as a new layer in one undo step, optional tray icon.
- **Languages:** English, Spanish, German.

## Building

You need a recent stable Rust toolchain and, for now, a checkout of
[Silverazo](https://github.com/btx-007/Silverazo) next to this repository: the shared `azo-*` crates are used
from `../Silverazo/crates`.

```
cargo build --release
```

This builds three programs in `target/release/`:

| Program | What it does |
|---|---|
| `colorazo` | The editor. `colorazo photo.jpg` opens a file; a second launch passes its files to the running copy. |
| `colorazo-launch` | Starts PhotoCraft with its control channel switched on, plus every installed azo app in linked mode. |
| `colorazo-cli` | Renders images from the command line with a preset or a settings file; `--lite` renders exactly what the filter plug-in would. |

### Installers

| System | Command | Result |
|---|---|---|
| Windows | `scripts/package-windows.ps1` (needs WiX Toolset 3) | `dist/Colorazo-<version>-x64.msi`, installs for the current user |
| macOS | `scripts/package-macos.sh` (needs `cargo-bundle`) | `dist/Colorazo-<version>-macos.zip` with an unsigned `Colorazo.app` |
| Linux | `scripts/package-linux.sh` | `dist/colorazo-<version>-linux-x64.tar.gz` with `install.sh` |

GitHub Actions (`.github/workflows/package.yml`) builds all three on every push to `main`. The user guide
(`docs/user-guide.html`, also under Help › User guide) is built from `docs/user-guide.src.html` by
`scripts/make-user-guide.ps1`; the icons in `packaging/icons` by `scripts/make-icons.py`.

Checks (formatting, lint, tests, and the engine's `no_std` WebAssembly build):

```
rustup target add wasm32-unknown-unknown
pwsh scripts/check.ps1      # or: sh scripts/check.sh
```

## Using it with PhotoCraft

1. Start `colorazo-launch` instead of PhotoCraft. It opens a linked PhotoCraft window and Colorazo (and
   Silverazo, if installed) in the background.
2. In that PhotoCraft, open a photo and press **Ctrl+Alt+C**. The image appears in Colorazo.
3. Adjust it, then press **Apply**. A new layer "Colorazo" appears above the active layer. One undo removes it;
   **Cancel** in Colorazo changes nothing.

The link uses PhotoCraft's local, token-protected control channel (127.0.0.1 only). What was verified about it
is written down in Silverazo's
[`docs/photocraft-api-findings.md`](https://github.com/btx-007/Silverazo/blob/main/docs/photocraft-api-findings.md).

### Filter plug-in

`plugins/colorazo-filter` is a small WebAssembly filter, **Colorazo**, that runs inside PhotoCraft with no
Colorazo window: pick one of 35 presets, then adjust strength, saturation, warmth, contrast and Dodge & Burn. It is
a lighter version of the editor: no presets that need the whole image at once, no Light Shaping or Auto Enhance, no local
adjustments, and on very large
images the widest blurs are reduced so that PhotoCraft's tiles fit together seamlessly.

```
cargo build -p colorazo-filter --release --target wasm32-unknown-unknown
```

Then add `target/wasm32-unknown-unknown/release/colorazo_filter.wasm` to PhotoCraft's plug-ins (Preferences ›
Plug-ins). PhotoCraft stops a filter after 60 seconds; the grainy film presets can need longer on photos above
about 18 MP (`docs/tuning.md`, Phase 9).

## Project layout

| Path | Contents |
|---|---|
| `crates/colorazo-core` | All of Colorazo's pixel math: working space, blending, the filter stack, 66 filters, presets, the plug-in's lite pipeline. Also builds as `no_std + alloc` for WebAssembly. |
| `crates/colorazo-app` | The egui desktop editor. |
| `crates/colorazo-cli` | Command-line renderer. |
| `crates/colorazo-launch` | The linked launcher. |
| `plugins/colorazo-filter` | The PhotoCraft filter plug-in (WebAssembly, no imports). |
| `../Silverazo/crates/azo-*` | Shared with Silverazo: core image maths, file I/O, PhotoCraft link, AI masks, UI widgets. |
| `assets/i18n` | Translations. |
| `docs/` | User guide, history and tuning notes. |
| `packaging/` | Installer definition (WiX), icons, Linux desktop files. |
| `samples/` | Sample renders and screenshots per phase; see `samples/README.md`. |

## License

[Apache License 2.0](LICENSE).

Colorazo is an independent project. It is not affiliated with any maker of photo-editing software, and the
filters, looks and presets use generic names.
