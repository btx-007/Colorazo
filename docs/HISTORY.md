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

## Phase 7: local adjustments (2026-12-17)

- Every filter section ends with "+ Add Local Adjustment" (§7, p.270). It offers Object and Area Selection AI,
  Control Point, Control Line, Control Polygon, Luminosity Mask, Color Mask, Depth Mask AI and Import Masks.
- The list, master switch, rename, invert, duplicate, link, copy/paste, the right-click menu, the Delete key, the
  mask overlay (M) and the on-image sliders are adapted from Silverazo (`colorazo-app/src/local.rs`). Each
  adjustment has one filter slider, **Op** (the filter's opacity there); Alt places the neutral variant (Op 0).
- Only the adjustments of the selected filter section are drawn on the image and react to the keys.
- AI masks use the shared `azo-ai` crate and the shared model folder, so a model Silverazo has downloaded is
  reused (`colorazo-app/src/ai.rs`).
- Engine: `FilterInstance::locals_enabled` (the master switch) and new tests.
- Acceptance tests pass:
  - a point with Op 100 on a filter at global opacity 0 shows the filter only under the point;
  - a neutral point fully over an Op-100 point halves it;
  - presets with `include_local` restore the adjustments;
  - deleting a filter deletes its adjustments.
- Screenshot `samples/phase7/app_local_point.jpg`: Black & White on the whole photo, with a neutral control point
  keeping the blue cap in colour.
- Not yet tried: the AI masks on a real photo inside Colorazo (the models were not available in the test
  environment; the code is the one Silverazo uses, with unit tests).

## Phase 8: files, standalone, PhotoCraft link (2026-12-18)

- Files (`colorazo-app/src/tasks.rs`, adapted from Silverazo):
  - File menu: Open (Ctrl+O, several at once), Open recent, Save (Ctrl+S), Save as (Ctrl+Shift+S), Save all and
    Export as JPEG / TIFF 8-bit / TIFF 16-bit (Quick Export, `<name>_CLZ`, numbered when the name is taken).
  - Dropped files open too.
  - Several images can be open at once. A strip at the bottom of the view switches between them, and each image
    keeps its own filters and history.
  - Colour profile and EXIF are kept.
- **Save and edit later**: the TIFF also stores the original and the settings, in tag 65001. Reopening it asks
  "Continue editing?". A Silverazo edit (tag 65000) opens as its result.
  - The original now comes back with its exact code values: a new `azo_io::read_edit_later_with` (Silverazo
    commit 7b4d225).
  - Acceptance test `edit_later_save_reopens_with_original_and_settings`.
- Standalone:
  - `colorazo image.jpg` opens the image.
  - Only one Colorazo runs: a second start hands its files to the running one (port 47876).
- PhotoCraft:
  - PhotoCraft menu: start PhotoCraft linked, get the image (also **Ctrl+Alt+C** from anywhere), and paste from
    the clipboard.
  - Apply adds the result as a new layer named "Colorazo". If PhotoCraft cannot place it, the result goes on the
    clipboard.
  - Cancel closes the image and leaves PhotoCraft unchanged.
- **Keep running in the notification area** (File menu): closing hides the window, and the tray icon (a colour
  wheel) shows the window, gets the image, or quits.
- `colorazo-launch` (the "PhotoCraft (Colorazo linked)" shortcut) uses the shared launcher.
  - When it starts PhotoCraft, it also starts every other installed azo app in the background
    (`--linked --tray`).
  - Both apps share one link folder and lock (Silverazo commit 4fe2fd1).
- Two-client probe: `cargo run --release -p azo-link --example two_clients` in the Silverazo repository.
- Screenshot `samples/phase8/app_two_images.jpg`: two open images in the strip and the new bottom bar.
- Still to check on the user's PC:
  - the two-client probe (its results go into `Silverazo/docs/photocraft-api-findings.md`);
  - Ctrl+Alt+A and Ctrl+Alt+C with both apps in the tray and one linked PhotoCraft.

## Phase 9: WASM filter plug-in (2026-12-18)

- `plugins/colorazo-filter`: the PhotoCraft filter plug-in, **Filter › Plug-ins › Colorazo**.
  - A WebAssembly module with no imports, using the same ABI as Silverazo's.
  - Its manifest is `org.colorazo.color` with these controls: Look (35 presets), Strength, Saturation, Warmth,
    Contrast.
- `colorazo-core/src/lite.rs`: the pipeline the plug-in runs. It works tile by tile with canvas coordinates and
  capped blurs. `colorazo-cli apply --lite` renders the same, and `colorazo-cli list` marks the presets the
  plug-in leaves out.
- Acceptance tests pass:
  - the import section is empty and the ABI exports exist;
  - the manifest read from the module equals the expected one;
  - PhotoCraft-sized tiles match the CLI lite render exactly (0/255);
  - tiles equal the whole image for every look;
  - the look count is fixed at 35.
- Faster maths, also used by the desktop app (results change by less than 3 millionths); see `docs/tuning.md`.
- Samples: `samples/phase9/lite_014.jpg`, `lite_030.jpg`, `lite_039.jpg` (`colorazo-cli --lite`).
- Still to do on the user's PC: install the plug-in in PhotoCraft (`plugin.install`) and time the slow looks.

## Phase 10: packaging and release (2026-12-18)

- **Windows installer** `packaging/windows/colorazo.wxs` (WiX 3), built by `scripts/package-windows.ps1` into
  `dist/Colorazo-<version>-x64.msi`:
  - per user, in `%LOCALAPPDATA%\Programs\Colorazo`, with its own UpgradeCode and component ids, so it installs
    next to Silverazo;
  - files: `colorazo.exe`, `colorazo-launch.exe`, `colorazo-cli.exe`, `plugins/colorazo_filter.wasm`, the user
    guide and the licence;
  - Start menu: "Colorazo", "PhotoCraft (Colorazo linked)", "Colorazo User Guide";
  - "Open with" for JPEG, PNG and TIFF (ProgID `Colorazo.Image`; never the default program);
  - the shared link folder `%APPDATA%\azo-link` is never touched, so uninstalling one app leaves the other working.
- **macOS** `scripts/package-macos.sh` (cargo-bundle, `org.colorazo.app`) and **Linux**
  `scripts/package-linux.sh` (tar.gz with `install.sh` and two `.desktop` files). Both are untested.
- **Version info** in the three programs (`build.rs` with `winresource`): name, description, version, icon.
- **Icons** `packaging/icons/` (colour wheel, as the tray icon), written by `scripts/make-icons.py`.
- **User guide** `docs/user-guide.src.html` → `docs/user-guide.html` (`scripts/make-user-guide.ps1`, pictures
  inlined), opened by the new **Help › User guide**. **Help › About** shows the version.
- **README** with Download, Privacy and Code signing policy sections; `docs/code-signing.md` lists the SignPath
  steps (project slug `colorazo`).
- **Release workflow** `.github/workflows/package.yml`: builds all three packages on every push to `main`
  (with the Silverazo checkout next to the repository, as in CI); a `v*` tag publishes a GitHub Release when
  Windows and Linux succeed, with or without the macOS package. SignPath signing runs only once the repository
  variable `SIGNPATH_ORGANIZATION_ID` is set.
- WiX is not installed on the development PC, so the first MSI is built by the workflow (artifact of the
  "Package" run for commit 0616001; the macOS job got no GitHub machine that time).
- **Acceptance passed on the user's PC (2026-12-18):** installed next to Silverazo, one linked PhotoCraft with
  both apps, round trips with Ctrl+Alt+C and Ctrl+Alt+A, and uninstalling one app left the other working.
  The first try failed with a token mismatch because the installed Silverazo was still 0.2.2 (before the
  shared link folder); Silverazo 0.3.0 fixed it.

## After phase 10: Dodge & Burn (2026-12-18)

- Filter 64 **Dodge & Burn** (`dodge_burn`), the user's idea: small areas darker than their surroundings get
  darker (Burn), brighter ones brighter (Dodge). Sliders Burn, Dodge, Size, Threshold; 7 looks (Standard, Subtle,
  Strong, Burn Only, Dodge Only, Fine Detail, Large Areas); categories Contrast, Detail, Tone. Runs on Oklab `L`,
  hue and chroma kept.
- The maths is shared with Silverazo (`azo-core/src/filters/dodge_burn.rs`, made in the Silverazo repository);
  Silverazo has it as a section of its own. Tuning notes in Silverazo's `docs/tuning.md`.
- Samples: `samples/dodge_burn/` (`db_standard`, `db_strong`, `db_fine`, `db_large`, and `crop_compare.jpg`:
  original, Standard and Strong at 1:1).

## After phase 10: Light Shaping (2026-12-18)

- Filter 65 **Light Shaping** (`light_shaping`), from the user's original Dodge & Burn idea (landscapes enhanced
  as with many radial filters by hand): broad areas lighter than their wide surroundings get brighter, darker
  ones darker, as soft pools; texture keeps its contrast. Sliders Brighten Light Areas, Darken Shadow Areas,
  Area Size, Follow Edges, Protect Highlights; 7 looks; categories Light, Tone. Not in the PhotoCraft plug-in
  (blurs of up to 9 × the area size).
- Shared maths in `azo-core/src/filters/light_shaping.rs`; Silverazo has it as a section too.
- Tile margins may now reach 100 % of the short side (was 25 %), so zoomed regions match the whole render.
- Sample: `samples/light_shaping/compare.jpg`. The user's foggy-forest photo and a woodpile photo were used for
  tuning (not committed).

## Release 0.1.0 (2026-12-18)

- First public release (`v0.1.0`): phases 0–10 plus Dodge & Burn (filter 64) and Light Shaping (filter 65),
  both tried by the user in the installed app. Built together with Silverazo 0.3.1 (same shared crates).

## Full-screen preview (2026-12-19)

- `F` / `F11`, View › Full screen or ⛶ in the toolbar; `Esc` or `F` ends it. Only the finished photo on black; the
  compare view and zoom come back afterwards. Same as in Silverazo 0.3.2 (user's idea). Released in 0.1.1.
- The photo is rendered from the full-size image (up to 64 MP) and shrunk to the screen, so it is sharper than the
  1600 px preview. The original's matching detail is now cut out in the render worker, not in the window.
- Screenshot mode: `COLORAZO_FULLSCREEN=1`.

## Release 0.1.1 (2026-12-19)

- Full-screen preview, and a Dodge & Burn slider in the PhotoCraft plug-in (plus `--dodge-burn` in the CLI). Built
  with the shared crates of Silverazo 0.3.2.

## Auto Enhance (2027-01-01)

- Filter 66 **Auto Enhance** (`auto_enhance`), the user's idea: one slider that makes a photo look better. It
  measures the photo, decides how much light, contrast, haze removal, detail and colour it needs, and applies all of
  it at once. Strength 50 = as measured; Photo Type General / Landscape / Portrait; Light, Color and Detail under
  Advanced; 7 looks; categories Basic, Color,
  Light. Rules, no AI model. Not in the PhotoCraft plug-in (needs the whole photo).
- Sample: `samples/auto_enhance/compare.jpg`.
- Two free portraits led to the Photo Type menu: skin and landscapes want opposite things. Tried by the user in the app.

## Release 0.1.2 (2027-01-01)

- Auto Enhance (filter 66) with its Photo Type menu.
- Photos taken with the camera on its side open upright (fixed in the shared `azo-io`).

## Ideas for after phase 10

- **Dodge & Burn filter** (user's idea, 2026-12-17): find small areas that are darker or brighter than their
  surroundings (difference to a blurred copy at a chosen size, above a threshold) and push them further:
  burn the dark ones and dodge the bright ones, with separate strengths and soft edges. Planned as filter 64,
  with its own looks and tests. **It must also be available in Silverazo** (user, 2026-12-17), so its pixel
  maths goes into the shared `azo-core` crate (made in the Silverazo repository, §2.2), and each app adds it to
  its own filter list: in Colorazo as a stack filter, in Silverazo as a filter working on the B&W image.

## Release 0.1.3 (2027-01-01)

- The linked start works with PhotoCraft 0.25 (fixed in the shared `azo-link`).
