# History

## Phase 0 (in the Silverazo repository, branch `phase0-azo-split`)
The shared crates `azo-core`, `azo-io`, `azo-link`, `azo-ai` and `azo-ui` were split out of Silverazo. A golden test
(64 presets plus 5 local cases on 3 images) gave the same hashes before and after the split. Additions:
- Oklab helpers.
- 8 colour grain profiles.
- A border colour option.
- `Region`.
- Encoded (working-space) file I/O.
- The `COLORAZO_TAG` for edit-later files.
- Shared link and model folders, with a one-time migration.

Still open:
- The GUI smoke test.
- Silverazo release 0.3.0.
- The `azo-v0.1.0` tag.

## Phase 1: workspace and engine skeleton
- Workspace, AGENTS.md, check scripts and CI.
- `colorazo-core`:
  - working space and colour helpers;
  - the 14 blending modes;
  - the settings model (at most 15 filters, JSON with unknown kinds dropped, clamp);
  - the filter registry, stats and the preview cache;
  - the render with mix, blend and the local opacity field;
  - tile and proxy renders;
  - the 40 built-in presets as recipes (built once their filters exist).
- Wired filters:
  - Levels & Curves
  - Selective Tones
  - Haze Removal
  - Film Grain
  - Grain Profiles
  - Image Borders
  - Vignette
  - Global Adjustments
  - White Balance
  - HSL
- `colorazo-cli apply` / `list`.

## Phase 2: filters A (tone, contrast, detail)
- All eleven filters are built:
  - Black & White
  - Pure Contrast
  - Deep Contrast
  - Detail Boost
  - Texture Contrast
  - Smart Contrast
  - High Key
  - Low Key
  - Center Light
  - Solarization
  - Bleach Bypass
- Acceptance tests pass:
  - Pure Contrast keeps Oklab a, b (|Δ| < 1e-3).
  - Smart Contrast agrees at proxy and full resolution, and in tiles.
  - High Key raises and Low Key lowers the mean L.
  - The §6.0 checks pass for every look.
- Presets that can now be built: 002, 004, 010, 021, 022, 027. Sample renders are in `samples/phase2/`.
- Black & White came after the Silverazo branch was merged: the B&W conversion moved to `azo-core`, and a
  structure with a free radius was added there (Silverazo main, golden hashes unchanged).

## Phase 3: filters B (colour)
- All 26 colour filters are built:
  - Color Grading, Colorize, Color Overlay, Color Contrast, Vibrance & Warmth
  - Two-Color Filter, Two-Color Custom
  - Graduated Color, Fog, ND, Custom
  - Light Balance, Skylight, Sunlight, Polarizer
  - Remove Color Cast, White Cleaner
  - Foliage, Autumn Warmth, Cross Processing, Duotone
  - Paper Toner, Paper & Ink, Style Toner, Infrared
- Fog (phase 4) came along, because Graduated Fog uses it.
- Acceptance tests pass:
  - Color Grading with all saturations 0 is the identity.
  - The balance does nothing with Global only.
  - Graduated ND keeps the hue.
  - White Balance makes a picked grey neutral (|a|, |b| < 0.005).
  - Remove Color Cast removes at least 90 % of a grey card's cast.
- 24 of the 40 presets can now be built. Sample renders are in `samples/phase3/`.

## Phase 4: light, softness, film (2026-12-17)

- New filters (16):
  - Soft Focus, Portrait Glow, Skin Smoothing, Halation, Pastel
  - Night Look, Muted Morning, Reflector
  - Blur Vignette, Lens Vignette
  - Film Looks: Faded, Modern, Toy, Early (one shared film model, `presets/films.rs`)
  - Old Photo, Instant Transfer
- All 63 filters of §6 are now built. All 40 presets build; `every_preset_builds` checks this.
- Acceptance tests pass:
  - Halation with sensitivity 0 only touches pixels above its threshold.
  - Grain is deterministic per seed and equal in tiles (the tile tests cover every filter and look).
  - Every look of every filter stays in range without NaN on the extreme test images.
- Benchmark `colorazo-cli --example bench`: 24 MP export 2.2 s (target 4 s). The proxy preview takes 214 ms,
  against a target of 80 ms. Speeding it up is an open task (see `tuning.md`).
- Sample renders are in `samples/phase4/`.
- Speed-up: mimalloc in the CLI and the app. Proxy preview 149 ms (target 80 ms on an 8-core PC; this laptop has 6
  cores), slider change 21 ms (target 30 ms), 24 MP export 1.6 s (target 4 s). Details in `tuning.md`.

## Phase 5: desktop app (2026-12-17)

- Every filter has a control list (`settings/<id>.rs` `CONTROLS`). The app builds its panels from these lists, so
  ranges and defaults still live only in the settings. A test checks that the lists match the settings' JSON keys.
- New crate `colorazo-app` (program `colorazo`), built on the shared `azo-ui`:
  - image view with Single / Split / Side by side, Fit and 1:1, and a sharp 1:1 tile when zoomed in;
  - histogram and the Filters stack: drag to reorder (one undo step), on/off, reset (Alt keeps local
    adjustments), remove, looks menu, blend mode menu, mix and opacity;
  - hover previews in every menu (looks, blend modes, films, tonings, grain, borders, Add filter), reverted when
    the pointer leaves;
  - special widgets: Color Grading wheel, HSL tiles with the hue range scale, levels and curves, pipettes;
  - on-image tools for the selected filter: centre points, Reflector direction, gradient line;
  - undo/redo, open by menu, command line or drag & drop; English, Spanish and German texts.
- Speed (bench): dragging a slider of the last of 8 filters on a 24 MP image redraws in 6 ms (158 fps; target
  15 fps). Screenshots are in `samples/phase5/`.

## Phase 6: presets, filters list, looks (2026-12-17)

- Engine: the `colorazo-preset` file format (`presets/file.rs`), the filter categories
  (`presets/filter_categories.rs`) and the category count test of §8.1 (Basic 9, Architecture 5, Color 9,
  Contrast 7, Creative 11, Landscape 9, Portrait 6, Vintage 7, Black & White 5; All Built-in 40).
- Left panel, adapted from Silverazo: search over presets and filters, Categories (built-in and personal),
  Presets with thumbnails, favourites and recently used, Last Edits, History, and the dialogs to rename, delete
  and create categories.
- **Filters list:** all 63 filters in alphabetical order, with nine category chips plus Favourites and
  Recently used. A click on a name adds the filter with its default look, and hovering previews it at the
  bottom of the stack. The chevron opens look thumbnails rendered from the open image: a click adds that look,
  the bookmark makes it the default (kept in `prefs.json`), and the star marks a favourite.
- Save Preset (button under the stack, File menu), Import, Export (one preset or all), Update preset.
- Acceptance tests pass:
  - the category counts;
  - export → import gives identical Settings;
  - the default look decides what a click on the filter name adds;
  - the default look survives a restart (prefs file round trip).
- Screenshots are in `samples/phase6/`.

## Ideas for after phase 10

- **Dodge & Burn filter** (user's idea, 2026-12-17): find small areas that are darker or brighter than their
  surroundings (difference to a blurred copy at a chosen size, above a threshold) and push them further:
  burn the dark ones and dodge the bright ones, with separate strengths and soft edges. Planned as filter 64,
  with its own looks and tests.
