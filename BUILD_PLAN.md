# BUILD PLAN — "Colorazo": a colour-effects filter editor in Rust + PhotoCraft link

Target executor: **OpenCode** (model: DeepSeek, possibly DeepSeek-Flash), or Claude Code.
Sister app of **Silverazo** (btx-007/Silverazo, the B&W editor). Colorazo reuses Silverazo's editor shell, file I/O,
presets/history, local adjustments, AI masks and PhotoCraft link through **shared crates** that live in the Silverazo
repository and are used here as git dependencies (decision of 2026-12-15).

Source of the feature list: *Nik Collection 9 User Guide*, chapter 07 (the colour-effects plug-in, pp. 267–330),
the "Shared interface and tools" chapter (pp. 25–137, blending modes pp. 130–133) and "Standalone mode" /
"Non-destructive workflow" (pp. 174–182). The guide has no text layer; page numbers below are the PDF page numbers.
Every feature on those pages is listed here; items we deliberately defer are marked **[DEFERRED]**.

> Naming: this is a clean-room re-implementation. Do **not** use the names "Nik", "DxO", "Color Efex", "Viveza",
> "Silver Efex", "U Point", "ClearView", "Film Efex", "Polaroid", or real film brand names anywhere in the UI, file
> names or assets. Filters whose names in the guide are product-like are renamed (table in §6.0). The product is
> called **Colorazo**, the executable `colorazo(.exe)`. Internal code may mention the original only in comments that
> cite the guide page.

---

## 0. Read this first (rules for the coding agent)

1. Work **phase by phase** (§12). Do not start a phase before the previous phase's acceptance checks pass.
2. After every task run `scripts/check.ps1` (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, and the no_std wasm build of `colorazo-core`). Fix every failure before moving on.
3. Never invent PhotoCraft commands. Use only what `Silverazo/docs/photocraft-api-findings.md` confirms. New probe
   results go into that file (in the Silverazo repo), because the link code is shared.
4. All pixel math lives in `colorazo-core` (Colorazo filters) or `azo-core` (shared filters). The GUI, CLI and WASM
   plug-in call into them and never duplicate them.
5. Every numeric parameter has its range and default in **one** place: the filter's `Params` struct in
   `colorazo-core/src/settings/` (Colorazo filters) or in `azo-core` (shared filters). The GUI reads ranges from there.
6. Each filter is one module with `pub const INFO: FilterInfo`, a `Params` struct and `pub fn apply(...)`, plus its own
   unit tests (§6.0).
7. When the plan gives a formula, implement exactly that formula first. Tune constants only in a later commit, with a
   note in `docs/tuning.md`.
8. `colorazo-core` and `azo-core` must build with `--no-default-features` (no_std + alloc, `libm`) for the wasm plug-in.
9. The wasm plug-in must have an empty import section. A test enforces this.
10. Do not change shared crates from the Colorazo repo. A needed change in a shared crate is made in the Silverazo repo,
    tested there against Silverazo too, released as a new `azo-v*` tag, then picked up here (§2.2).
11. Commit after each finished task with a message `phase N: <task>`.

---

## 1. Architecture

Same three deliverables as Silverazo (the PhotoCraft constraints are identical, see Silverazo BUILD_PLAN §1):

| # | Deliverable | What it does |
|---|---|---|
| A | `colorazo.exe` (desktop app, Rust + egui) | The full editor: a stack of up to 15 colour/effect filters with blending modes, opacity, looks, presets and local adjustments. Works standalone (open/save TIFF/JPEG/PNG) **and** linked to PhotoCraft. |
| B | PhotoCraft link | Uses the **same** linked PhotoCraft instance as Silverazo (shared port, token and exchange folder, §11). Global hotkey `Ctrl+Alt+C` = "edit current PhotoCraft image in Colorazo". Apply places the result back as a new layer "Colorazo". |
| C | `colorazo_filter.wasm` (PhotoCraft filter plug-in) | **Filter › Plug-ins › Colorazo**: applies the built-in presets that are plug-in-safe, with a few sliders, inside PhotoCraft. No imports, cannot open the app. |

User-visible flow: as Silverazo, with `Ctrl+Alt+C` instead of `Ctrl+Alt+A`. Both apps can sit in the tray at the same
time; each hotkey opens its own app.

---

## 2. Repositories and workspace layout

### 2.1 Shared crates (in the Silverazo repository, created in phase 0)

| Crate | Comes from (Silverazo today) | Contents |
|---|---|---|
| `azo-core` | `silverazo-core` (generic parts) | `image.rs`, `color.rs` (+ new Oklab helpers), `math.rs`, `blur.rs`, `noise.rs`, `par.rs`, `tables.rs`, `local/{b64,field,mask}.rs`, shared filters `curves`, `selective_tones`, `haze`, `grain` (+ profile table), `toning` (+ toning table), `vignette` (+ presets), `burn`, `borders` (+ presets), tone helpers from `basic` (brightness, contrast curve, structure, tone weights), `presets/file.rs` (generic preset file format). no_std + alloc capable. |
| `azo-io` | `silverazo-io` | TIFF/JPEG/PNG read/write, EXIF, ICC passthrough, "edit later" TIFF (the private tag number and app id become parameters). |
| `azo-link` | `silverazo-photocraft` + logic of `silverazo-launch` | Control-channel client, PhotoCraft detection, linked launch, token/port/exchange handling. App name, layer/file name and hotkey come from a `LinkApp` struct. |
| `azo-ai` | `silverazo-ai` | Object/area/depth masks (candle, CPU). Model cache moves to a shared folder `<data dir>/azo/models` so the models download once for both apps (migrate Silverazo's existing folder on first start). |
| `azo-ui` | generic parts of `silverazo-app` | `widgets.rs` (sliders, number fields), `view.rs` (image view, zoom, navigator, compare modes), `render.rs` (render thread, generic over an engine trait), `history.rs`, `library.rs` (presets, categories, Last Edits, favourites), `i18n.rs` (shared + app string files), `tasks.rs`, `tray.rs`, the common Preferences tabs, `local_ui.rs` (mask tools, list, overlays, on-image sliders; the slider set comes from the app), `ai.rs` (AI-mask UI), loupe, histogram, toasts. |

Silverazo keeps: `silverazo-core` (B&W conversion, films, selective colorization, settings, pipeline, presets, lite
pipeline), `silverazo-app` (thin: its panels and wiring on top of `azo-ui`), `silverazo-cli`, `silverazo-launch`
(tiny `main` over `azo-link`), `plugins/silverazo-filter`.

`azo-ui` defines the contract an app implements (a sketch; phase 0 settles the details):

```rust
pub trait EditorApp: 'static {
    type Settings: Clone + PartialEq + Serialize + DeserializeOwned + Send + Sync + 'static;
    const INFO: AppInfo;        // name, ids, config dir, export suffix, TIFF tag, default hotkey, layer name
    fn neutral() -> Self::Settings;
    fn render(src: &ImageF32, s: &Self::Settings, ctx: &RenderCtx) -> ImageF32;
    fn left_panel_filters(ui: &mut Ui, s: &mut Self::Settings, out: &mut PanelOut);
    fn right_panel(ui: &mut Ui, s: &mut Self::Settings, out: &mut PanelOut);
    fn local_slider_set(s: &Self::Settings, target: LocalTarget) -> &'static [LocalSliderDef];
    fn builtin_presets() -> &'static [BuiltinPreset];
}
```

### 2.2 Versioning of the shared crates
- The Silverazo repo tags shared releases `azo-v0.MINOR.PATCH`. Colorazo's `Cargo.toml` pins a tag:
  `azo-core = { git = "https://github.com/btx-007/Silverazo", tag = "azo-v0.1.0" }` (same for every `azo-*` crate).
- A breaking change bumps MINOR. Both apps move to it in their own time; Silverazo always uses the shared crates by
  **path**, so it is the first user of every change.
- Local development across both repos: a `[patch."https://github.com/btx-007/Silverazo"]` section in
  `.cargo/config.toml` (git-ignored) pointing at `../Silverazo/crates/azo-*`.

### 2.3 Colorazo repository (folder `Colorazo`, GitHub `btx-007/Colorazo`, licence Apache-2.0)

```
colorazo/
├─ Cargo.toml                  # [workspace], resolver = "2", azo-* as git deps
├─ AGENTS.md                   # = section 0
├─ BUILD_PLAN.md               # this file
├─ docs/{tuning.md, user-guide.src.html, HISTORY.md}
├─ assets/{i18n/{en,es,de}.json, icons/, looks/ (look thumbnails are rendered at runtime, not stored)}
├─ scripts/{check.ps1, check.sh, make-user-guide.ps1}
├─ crates/
│  ├─ colorazo-core/          # no_std + alloc capable; feature "std" (default) adds rayon
│  │  └─ src/{lib.rs, space.rs (working space, Oklab, fit), blend.rs, stack.rs (Stack, FilterInstance),
│  │          registry.rs (FilterKind ⇄ INFO ⇄ apply), stats.rs, cache.rs, settings/ (Params per filter),
│  │          filters/<one module per filter of §6>, presets/{builtin.rs, films.rs, cross.rs, styles.rs},
│  │          lite.rs (plug-in pipeline)}
│  ├─ colorazo-app/           # binary "colorazo": implements azo_ui::EditorApp
│  ├─ colorazo-cli/           # binary "colorazo-cli": headless apply for tests & batch
│  └─ colorazo-launch/        # tiny binary over azo-link
└─ plugins/
   └─ colorazo-filter/        # cdylib, wasm32-unknown-unknown, no imports
```

Dependencies: as Silverazo (eframe/egui 0.38, rfd, arboard, global-hotkey, tray-icon, directories, serde_json, chrono,
log, crossbeam-channel, winresource), plus the `azo-*` crates. Rust stable; `rustup target add wasm32-unknown-unknown`.

---

## 3. Image model and colour handling

- Input: `azo-io` decodes to `ImageF32` linear sRGB 0..1 (as Silverazo). Colorazo then converts once to the
  **working space E**: sRGB-encoded RGB, f32, one value per channel. The whole filter stack runs in E; output is
  written from E directly. 16-bit stays 16-bit (f32 internally).
- Helpers in `colorazo-core/src/space.rs` (use `azo-core` primitives):
  - `lin(p)`, `enc(q)`: sRGB EOTF and its inverse. Use the 4096-entry tables of `azo-core/tables.rs` with linear
    interpolation; the error must stay below 1e-4.
  - `Y(p) = 0.2126 r + 0.7152 g + 0.0722 b` on encoded values (luma).
  - `oklab(p)` / `from_oklab(L, a, b)` via linear RGB; `C = √(a²+b²)`, `h = atan2(b, a)`.
  - `hsv(p)` for hue weights (the UI's hue scale is the RGB colour wheel: Red 0°, Orange 30°, Yellow 60°, Green 120°,
    Cyan 180°, Blue 240°, Purple 270°, Magenta 300°).
  - `hue_rgb(h, s)`: HSV(h, s, 1) scaled so that `Y = 0.5` (a mid-grey-bright colour of hue h).
  - `sat(p, k) = Y + k·(p − Y)` (k = 0 grey, 1 unchanged).
  - `setL(p, L')`: Oklab with the same a, b and lightness L'.
  - `fit(p)`: if any channel is outside 0..1, move p toward `Y(p)` until all channels fit (keeps luma), then clamp.
    Every filter ends with `fit`.
  - `warm(p, t)` (t in −1..1): in linear light multiply by `(1 + 0.10t, 1 + 0.02t, 1 − 0.12t)`, then rescale so the
    linear luminance is unchanged.
  - Tone weights (shared): `wS(L) = 1 − smooth(0, 0.5, L)`, `wH(L) = smooth(0.5, 1, L)`, `wM(L) = 1 − (2L − 1)²`.
  - Tone tools from `azo-core` (brightness, contrast curve, structure, selective tones, levels & curves) take a grey
    value 0..1. In Colorazo they run on **Oklab L** and the result is put back with `setL` (hue and chroma kept).
- Blur: `blurE(img, r)` / `blurLin(img, r)` = gaussian (3 box passes, `azo-core/blur.rs`) on encoded or linear values,
  `σ = r · S / 100` with `S = min(w, h)` ("radius in %"), so proxy and full renders agree.
- Noise: `azo-core/noise.rs`, seeded by absolute pixel coordinates + seed, so tiles, bands and proxy agree.
- Masks: `G` (linear gradient) and `R` (radial) helpers, §6.0.

---

## 4. Settings model (single source of truth)

```rust
pub struct Settings {               // serde, "format": "colorazo-settings", "version": 1
    pub stack: Vec<FilterInstance>, // ≤ 15, applied top to bottom
}
pub struct FilterInstance {
    pub uid: u32,              // stable id inside this Settings (history, local adjustments)
    pub kind: FilterKind,      // stable string id in JSON, e.g. "color_grading"
    pub enabled: bool,         // header switch
    pub look: Option<u8>,      // look last chosen from the look menu (display only; params hold the values)
    pub blend: BlendMode,      // default Normal (§5.2)
    pub mix: f32,              // 0..100 %, default 100: the number next to the blend menu
    pub opacity: f32,          // 0..100 %, default 100: the Opacity slider at the bottom of the section
    pub params: FilterParams,  // enum, one variant per filter (§6)
    pub locals: Vec<LocalAdj>, // local adjustments of this filter (§7)
    pub collapsed: bool,       // UI only, not part of equality for history
}
```

- `Settings::default()` = **000 Neutral** = empty stack. The image opens unchanged (p.268).
- The same filter may appear several times (p.270, p.330). Adding a 16th filter shows a warning box
  "At most 15 filters. Remove one first." and adds nothing (p.270).
- Adding a filter inserts it at the bottom of the stack with its **default look** (§8.2), or with the look the user
  clicked.
- `Settings::clamp()` clamps every value into range. Unknown keys are ignored and missing keys take defaults, so old
  presets keep loading. An unknown `kind` is dropped with a log warning.
- Section header reset (round arrow) sets `params` back to the default look's values, `blend`, `mix` and `opacity` back
  to defaults, and deletes the local adjustments; **Alt+click** on reset keeps them (as Silverazo).

---

## 5. Processing pipeline

### 5.1 Order
`fn render(src: &ImageE, s: &Settings, ctx: &RenderCtx, cache: &mut StackCache) -> ImageE`

```
cur = src
for f in s.stack where f.enabled:
    fx    = apply(f.kind, cur, f.params, ctx, stats(f, cur))   // filter result, fit() applied
    b     = if f.kind.blend_allowed { blend(cur, fx, f.blend) } else { fx }
    α(x)  = (f.mix / 100) · opacity_field(f, x)                 // §7.3; no locals ⇒ f.opacity / 100
    cur   = lerp(cur, b, α(x))
return clamp01(cur)
```

- **Stats** (`stats.rs`): filters that need whole-image numbers (Smart Contrast, Remove Color Cast in auto mode,
  Solarization range) compute them from the **proxy** version of their input and store them in `RenderCtx`, keyed by
  the hash of the stack up to that filter. The full-resolution and tiled renders reuse the proxy's stats, so all
  renders agree.
- **Stack cache** (`cache.rs`): keep the output of each filter of the last preview render, keyed by the hash of
  `(source id, stack[0..=i])`. While the user drags a slider of filter k, rendering restarts from the cached output of
  filter k − 1. This is required for live preview of deep stacks.
- Performance targets (8-core PC, CPU): proxy (longest side 1600 px) with 5 typical filters ≤ 80 ms; one change in the
  last filter ≤ 30 ms with the cache; full 24 MP render of a 5-filter stack ≤ 4 s. Record them in `docs/tuning.md`.

### 5.2 Blending modes (pp. 130–133)
Per channel on encoded values, `a` = filter input (base), `b` = filter result (blend):

| Group | Mode | Formula |
|---|---|---|
| Normal | Normal | `b` |
| Darken | Darken | `min(a, b)` |
| | Multiply | `a·b` |
| | Color Burn | `b = 0 ? 0 : 1 − min(1, (1 − a)/b)` |
| Lighten | Lighten | `max(a, b)` |
| | Screen | `1 − (1 − a)(1 − b)` |
| | Screen ×2 | `screen(screen(a, b), b)` |
| | Color Dodge | `b = 1 ? 1 : min(1, a/(1 − b))` |
| Contrast | Overlay | `a < 0.5 ? 2ab : 1 − 2(1 − a)(1 − b)` |
| | Soft Light | W3C compositing formula |
| | Hard Light | `overlay(b, a)` |
| | Relighten | `b < 0.5 ? 2ab : a^(1 / (1 + 2(2b − 1)))` (neutral at b = 0.5, brightens with a gamma power instead of screen) |
| Difference | Difference | `|a − b|` |
| | Exclusion | `a + b − 2ab` |

- The menu shows the groups with separators, in this order; hovering an entry previews it live; the default is Normal
  for every filter (p.131).
- No blend menu (always Normal) for: Image Borders, Instant Transfer, Vignette, Blur Vignette, Lens Vignette (p.131).

---

## 6. Filters — exact algorithms (pp. 274–328)

### 6.0 Conventions

Every filter module exports:
```rust
pub const INFO: FilterInfo = FilterInfo {
    id: "color_grading", name_key: "filter.color_grading", page: 279,
    blend_allowed: true, plugin_safe: true, needs_stats: false,
    looks: &LOOKS,           // ≥ 1; LOOKS[0] is the factory default look
};
pub struct Params { ... }    // serde, Default = neutral values; RANGES const next to it
pub fn apply(img: &ImageE, p: &Params, ctx: &RenderCtx, stats: Option<&Stats>) -> ImageE;
```
Tests per filter: neutral params ⇒ output == input within 1e-6 (where a neutral setting exists); no NaN on all-black,
all-white and saturated-primary images; tiled render == whole render; the look list loads and clamps.

Notation: `p` encoded pixel; `t = v/100` for % sliders; `smooth` = smoothstep; `lerp(a, b, t)`.
- Linear gradient `G(x, y; shift, angle, transition)`: unit normal `n = (−sin θ, cos θ)` (θ = angle, 0 = horizontal
  line), centre `c = (0.5, 0.5 + 0.5·shift)` in image fractions, `d = ((x, y) − c)·n` in units of `S`,
  `G = 1 − smooth(−T/2, T/2, d)` with `T = 0.02 + 0.98·transition`. G = 1 is the **upper** part.
- Radial `R(x, y; centre, size, shape)`: the shared vignette shape of `azo-core` (circle → rectangle), 0 in the
  centre area, 1 at the edges.
- Hue window `Wh(h; centre, width, soft)`: 1 inside `|Δh| ≤ width/2`, smooth fall-off over `soft` degrees, 0 outside
  (Δh wraps at 360°). Colour weights are multiplied by `smooth(0.05, 0.2, s)` (HSV saturation) so greys are not hit.
- Foliage mask `F(p) = Wh(h; 105°, 90°, 25°) · smooth(0.12, 0.3, s) · smooth(0.05, 0.15, v)`.

Clean-room names (left: guide name and page; right: Colorazo name and id):

| Guide (page) | Colorazo name · id | Guide (page) | Colorazo name · id |
|---|---|---|---|
| B/W Conversion (274) | Black & White · `bw` | Graduated User Defined (301) | Graduated Custom · `grad_custom` |
| Bi-Color Filters (275) | Two-Color Filter · `bicolor` | Halation (302) | Halation · `halation` |
| Bi-Color User Defined (275) | Two-Color Custom · `bicolor_custom` | HSL (304) | HSL · `hsl` |
| Bleach Bypass (276) | Bleach Bypass · `bleach_bypass` | High Key (310) | High Key · `high_key` |
| Brilliance / Warmth (276) | Vibrance & Warmth · `vibrance_warmth` | Image Borders (311) | Image Borders · `borders` |
| Classical Soft Focus (277) | Soft Focus · `soft_focus` | Indian Summer (311) | Autumn Warmth · `autumn` |
| ClearView (277) | Haze Removal · `haze` | Infrared Film (312) | Infrared · `infrared` |
| Color Grading (279) | Color Grading · `color_grading` | Ink (313) | Paper & Ink · `paper_ink` |
| Color Stylizer (286) | Color Overlay · `color_overlay` | Levels & Curves (313) | Levels & Curves · `curves` |
| Colorize (287) | Colorize · `colorize` | Low Key (314) | Low Key · `low_key` |
| Contrast Color Range (287) | Color Contrast · `color_contrast` | Midnight (315) | Night Look · `night` |
| Contrast Only (288) | Pure Contrast · `pure_contrast` | Monday Morning (315) | Muted Morning · `muted_morning` |
| Cross Balance (288) | Light Balance · `light_balance` | Old Photo (316) | Old Photo · `old_photo` |
| Cross Processing (289) | Cross Processing · `cross_process` | Paper Toner (316) | Paper Toner · `paper_toner` |
| Dark Contrasts (289) | Deep Contrast · `deep_contrast` | Pastel (317) | Pastel · `pastel` |
| Darken / Lighten Center (290) | Center Light · `center_light` | Photo Stylizer (317) | Style Toner · `style_toner` |
| Detail Extractor (290) | Detail Boost · `detail_boost` | Polarization (318) | Polarizer · `polarizer` |
| Duplex (291) | Duotone · `duotone` | Polaroid Transfer (318) | Instant Transfer · `instant_transfer` |
| Dynamic Skin Softener (291) | Skin Smoothing · `skin` | Pro Contrast (319) | Smart Contrast · `smart_contrast` |
| Film Efex: Faded (292) | Film Look: Faded · `film_faded` | Reflector Efex (319) | Reflector · `reflector` |
| Film Efex: Modern (292) | Film Look: Modern · `film_modern` | Remove Color Cast (320) | Remove Color Cast · `remove_cast` |
| Film Efex: Nostalgic (293) | Film Look: Toy Camera · `film_toy` | Selective Tones (321) | Selective Tones · `selective_tones` |
| Film Efex: Vintage (293) | Film Look: Early Color · `film_early` | Skylight Filter (322) | Skylight · `skylight` |
| Film Grain (294) | Film Grain · `film_grain` | Solarization (322) | Solarization · `solarize` |
| Film Grain (Branded) (294) | Grain Profiles · `grain_profiles` | Sunlight (323) | Sunlight · `sunlight` |
| Fog (296) | Fog · `fog` | Tonal Contrast (324) | Texture Contrast · `texture_contrast` |
| Foliage (296) | Foliage · `foliage` | Vignette Filter (324) | Vignette · `vignette` |
| Glamour Glow (297) | Portrait Glow · `portrait_glow` | Vignette: Blur (325) | Blur Vignette · `blur_vignette` |
| Global Adjustments (298) | Global Adjustments · `global` | Vignette: Lens (326) | Lens Vignette · `lens_vignette` |
| Graduated Filters (300) | Graduated Color · `grad_color` | White Balance (327) | White Balance · `white_balance` |
| Graduated Fog (300) | Graduated Fog · `grad_fog` | White Neutralizer (328) | White Cleaner · `white_cleaner` |
| Graduated Neutral Density (301) | Graduated ND · `grad_nd` | | |

That is **63 filters**. Each subsection below gives: params `name range (default)`; looks; algorithm. "Looks" are named
parameter sets shown in the filter's look menu; numbers are 01, 02, …; look 01 is the factory default. Unlisted params
in a look keep their default.

### 6.1 Black & White · `bw` (p.274)
- `mode` Conversion | Tonal Enhancer | Dynamic Contrast (Conversion). Common: `filter_hue` 0..360° (30),
  `filter_strength` 0..100 (0), `brightness` −100..100 (0), `contrast` −100..100 (0).
  Tonal Enhancer adds `highlights`, `midtones`, `shadows` −100..100 (0). Dynamic Contrast adds `dynamic` 0..100 (40).
  The UI shows only the controls of the chosen mode (p.274).
- Looks: 01 Neutral · 02 Red Filter (hue 0, strength 60) · 03 Yellow Filter (hue 55, 60) · 04 Green Filter (hue 120, 50) ·
  05 Strong Contrast (Dynamic Contrast, dynamic 70, contrast 20) · 06 Soft Tones (Tonal Enhancer, highlights −20, shadows 25).
- Algorithm: grey `g` = the shared B&W conversion with colour filter from `azo-core` (Silverazo §6.1, hue + strength,
  same formula); brightness and contrast with the shared tone helpers; Tonal Enhancer adds
  `g += 0.25·(th·wH + tm·wM + ts·wS)`; Dynamic Contrast adds `g += 1.5·td·(g − blur(g, 2 %))`. Output `(g, g, g)`.

### 6.2 Two-Color Filter · `bicolor` (p.275)
- `set` Cool/Warm | Moss | Violet/Rose | Teal/Magenta | Sky/Sand | Green/Brown (Cool/Warm); `variation` 1..4 (1);
  `blend` 0..100 (50); `shift` −100..100 (0); `rotation` −180..180° (0).
- Set → (upper hue, lower hue): Cool/Warm (215, 35), Moss (75, 40), Violet/Rose (275, 330), Teal/Magenta (180, 320),
  Sky/Sand (200, 45), Green/Brown (110, 25). Variation 1..4 → colour saturation 0.20, 0.35, 0.50, 0.65 (p.275: "four variations").
- Looks: one per set with variation 2 (6 looks, 01 = Cool/Warm).
- Algorithm: `m = G(shift, rotation, blend)`; `c = lerp(hue_rgb(h_low, s), hue_rgb(h_up, s), m)`; `out = softlight(p, c)`.

### 6.3 Two-Color Custom · `bicolor_custom` (p.275)
- `upper_hue`, `lower_hue` 0..360° (210, 40); `strength` 0..100 (50) (= saturation 0..0.8); `blend`, `shift`, `rotation` as §6.2.
- Looks: 01 Blue/Amber · 02 Rose/Gold (330, 45) · 03 Teal/Orange (185, 25, strength 60).
- Algorithm: as §6.2 with the two chosen hues.

### 6.4 Bleach Bypass · `bleach_bypass` (p.276)
- `brightness` −100..100 (0), `saturation` −100..100 (−40), `global_contrast` 0..100 (50), `local_contrast` 0..100 (40).
- Looks: 01 Classic · 02 Soft (saturation −25, global 30, local 20) · 03 Hard (saturation −55, global 80, local 60) ·
  04 Cool (as 01, then `warm(−0.3)`).
- Algorithm: `g = Y(p)`; `q = overlay(p, g)` (luminance over colour, the classic silver-retention look) mixed
  `lerp(p, q, tg)`; `q = sat(q, 1 + ts)`; local contrast = shared structure on L, σ 1.5 %, amount `tl`; brightness
  shared on L.

### 6.5 Vibrance & Warmth · `vibrance_warmth` (p.276)
- `saturation` −100..100 (0), `vibrance` −100..100 (25), `warmth` −100..100 (15).
- Looks: 01 Default · 02 Cool Vivid (vibrance 40, warmth −20) · 03 Warm Gentle (vibrance 15, warmth 35).
- Algorithm: `sat(p, 1 + ts)`; vibrance: `s` = HSV saturation, skin `k = Wh(h; 25°, 30°, 15°)`,
  `sat(p, 1 + tv·(1 − s)²·(1 − 0.6k))`; then `warm(p, tw)`.

### 6.6 Soft Focus · `soft_focus` (p.277; screenshot p.270)
- `method` 1..3 (1); `diffused_detail` 0..100 (55); `strength` 0..100 (80); `brightness` −100..100 (0);
  `shadows` 0..100 (0); `highlights` 0..100 (10).
- Looks: 01 Classic · 02 Dreamy (method 2, detail 75, strength 90, highlights 30) · 03 Subtle (detail 35, strength 45).
- Algorithm (linear light): `σ = (0.3 + 2.7·td) %`. Method 1: `B = blurLin(p, σ)`; 2: `B = max(p, blurLin(p, σ))`
  (light spreads, darks stay); 3: `B = 0.5·blurLin(p, σ) + 0.5·blurLin(p, 3σ)`. Brightness scales B by `2^(0.5·tb)`.
  Per-pixel amount `k = 0.6·tst·(1 + tsh·wS(L) + thl·wH(L)) / (1 + max(tsh, thl))`. `out = enc(lerp(lin p, B, k))`.

### 6.7 Haze Removal · `haze` (p.277–278)
- `intensity` 0..100 (slider default 0; look 01 sets 70, as in the guide's screenshot).
- Looks: 01 Standard (70) · 02 Light (35) · 03 Strong (95).
- Algorithm: the shared haze removal of `azo-core` (Silverazo §6.6), on linear RGB. `needs_stats = false`
  (the shared filter's atmospheric light is estimated per tile from a downscaled copy; keep that behaviour).

### 6.8 Color Grading · `color_grading` (pp. 279–286)
- Four ranges: `global`, `shadows`, `midtones`, `highlights`, each `hue` 0..360°, `saturation` 0..100, `luminance`
  −100..100 (all 0 = picker at the wheel centre). `balance` −100..100 (0).
- Looks (01 is the default, p.285): 01 Warm Light (3 ranges: sh 220/15, mi 35/12, hi 45/18) ·
  02 Forest (2: sh 150/20, hi 50/15) · 03 Cinema Teal (3: sh 190/30, mi 200/8, hi 35/22) ·
  04 Cinema Gold (3: sh 210/20, mi 40/10, hi 45/30, balance 20) · 05 Deep Landscape (4: gl 30/5, sh 230/25, mi 110/8, hi 45/15) ·
  06 Gentle Portrait (4: gl 25/6, sh 260/10, mi 25/10, hi 40/12) · 07 Neutral (0 ranges).
  (Format: range hue/saturation; the number in brackets is how many ranges the look uses.)
- Algorithm (Oklab): pivot `m = 0.5 − 0.25·tb` (balance right ⇒ more weight to highlights, left ⇒ shadows, p.283);
  `wS' = 1 − smooth(0, m, L)`, `wH' = smooth(m, 1, L)`, `wM' = clamp01(1 − ((L − m)/max(m, 1 − m))²)`, global weight 1.
  For each range r: direction `(ar, br)` = Oklab a, b of `hue_rgb(h_r, 1)` normalised; `C_r = 0.12·s_r`.
  `a += Σ w_r·C_r·ar`, `b += Σ w_r·C_r·br`, `L += Σ w_r·0.15·lum_r`. A range whose saturation is 0 has no colour
  effect (p.286). Balance has no effect if only Global is used (p.283).
- UI (pp. 281–283): global button + three range dots and swatches; colour wheel (fixed centre, no rotation) with one
  picker per range and a hue handle on the rim; **Alt** constrains to the circle (keep saturation), **Shift** to the
  radial line (keep hue); **Ctrl**-click selects several pickers and moves them together (rotate = hue, in/out =
  saturation); "sliders" button toggles Hue/Saturation/Luminance sliders vs the H S L number row (click to type, ↑/↓ ±1,
  Shift ±10, PgUp/PgDn max/min, drag on the label); reset button per range; double-click a range dot or picker resets it;
  Balance slider with a shadows→highlights colour scale.

### 6.9 Color Overlay · `color_overlay` (p.286)
- `hue` 0..360° (35), `color_saturation` 0..100 (60), `strength` 0..100 (40), `original_saturation` −100..100 (0).
- Looks: 01 Amber · 02 Steel Blue (hue 210) · 03 Rose (hue 340, strength 30) · 04 Olive (hue 70) · 05 Faded (strength 25, original −40).
- Algorithm: `q = sat(p, 1 + to)`; `c = setL(hue_rgb(h, tcs), L(q))`; `out = lerp(q, c, tst)`.

### 6.10 Colorize · `colorize` (p.287)
- `method` 1..5 (1); `hue` 0..360° (30); `color_saturation` 0..100 (60); `strength` 0..100 (50);
  `brightness` −100..100 (0); `contrast` −100..100 (0).
- Methods (colour/contrast relationship): 1 Soft Light, 2 Color (Oklab: keep L, take a, b of the colour), 3 Overlay,
  4 Multiply (brightened by 1/Y(c)·0.5), 5 Screen.
- Looks: 01 Warm Ink · 02 Cyan Night (method 2, hue 195) · 03 Copper (method 3, hue 25, strength 65) ·
  04 Purple Haze (method 5, hue 280, strength 35) · 05 Sepia (method 2, hue 35, sat 45, strength 80).
- Algorithm: `c = hue_rgb(h, tcs)`; `m = method(p, c)`; `out = lerp(p, m, tst)`; brightness/contrast shared on L.

### 6.11 Color Contrast · `color_contrast` (p.287)
- `hue` 0..360° (30); `contrast` 0..100 (50); `brightness` −100..100 (0); `saturation` −100..100 (0).
- Looks: 01 Orange/Blue · 02 Red/Cyan (hue 0) · 03 Green/Magenta (hue 120) · 04 Yellow/Violet (hue 60).
- Algorithm: `d = cos(h_p − h)·s_p` (−1..1: +1 at the chosen hue, −1 at its opposite);
  `L' = L + 0.25·tc·d·(1 − |2L − 1|)`; `setL`; then saturation and brightness.

### 6.12 Pure Contrast · `pure_contrast` (p.288)
- `brightness` −100..100 (0); `contrast` −100..100 (30); `saturation` −100..100 (0);
  `method` Standard | Dynamic (Standard; Dynamic = local contrast).
- Looks: 01 Normal · 02 Soft (contrast 15) · 03 Strong (contrast 60) · 04 Dynamic (method Dynamic, contrast 40).
- Algorithm: shared contrast curve (Standard) or shared structure σ 3 % (Dynamic) on Oklab L only, so object colours
  (hue and chroma) do not change (p.288); then saturation and brightness.

### 6.13 Light Balance · `light_balance` (p.288)
- `direction` Daylight→Tungsten (cool) | Tungsten→Daylight (warm) (warm); `strength` 0..100 (50);
  `brightness` −100..100 (0); `contrast` −100..100 (0).
- Looks: 01 Warm Up · 02 Cool Down (cool) · 03 Gentle Warm (strength 25).
- Algorithm (linear): gains cool `(0.82, 0.94, 1.22)`, warm `(1.20, 1.02, 0.78)`; `g = lerp(1, gains, t)`;
  rescale to keep linear luminance; then brightness/contrast on L.

### 6.14 Cross Processing · `cross_process` (p.289)
- `method` N1..N4 (negative film in slide chemistry) | S1..S4 (slide film in negative chemistry) (N1); `strength` 0..100 (60).
- Each method = three channel curves `c(x) = lift + (gain − lift)·x^γ` (table in `presets/cross.rs`):

| Method | R (lift, γ, gain) | G | B |
|---|---|---|---|
| N1 | 0.04, 0.85, 1.00 | 0.02, 0.95, 0.98 | 0.08, 1.25, 0.85 |
| N2 | 0.00, 0.80, 1.00 | 0.05, 0.90, 1.00 | 0.12, 1.30, 0.80 |
| N3 | 0.06, 1.10, 0.95 | 0.00, 0.85, 1.00 | 0.10, 1.15, 0.90 |
| N4 | 0.02, 0.75, 1.00 | 0.00, 0.80, 0.97 | 0.15, 1.40, 0.75 |
| S1 | 0.00, 1.15, 1.00 | 0.04, 0.95, 1.00 | 0.10, 0.85, 0.92 |
| S2 | 0.08, 1.05, 0.96 | 0.00, 1.10, 1.00 | 0.05, 0.80, 1.00 |
| S3 | 0.00, 0.90, 1.00 | 0.06, 1.20, 0.94 | 0.12, 0.90, 0.90 |
| S4 | 0.05, 1.25, 1.00 | 0.03, 1.05, 0.98 | 0.00, 0.75, 1.00 |

- Looks: one per method (8). Algorithm: `out = lerp(p, (cR(r), cG(g), cB(b)), t)`.

### 6.15 Deep Contrast · `deep_contrast` (p.289)
- `detail` 0..100 (50); `dark_contrast` 0..100 (50); `brightness` −100..100 (0); `saturation` −100..100 (−20).
- Looks: 01 Standard · 02 Gritty (detail 80, dark 70) · 03 Gentle (detail 30, dark 30, saturation 0).
- Algorithm on Oklab L: shared structure σ 0.6 % amount `td` + σ 3 % amount `0.5·tk`; then `L' = L^(1 + 0.4·tk)`
  (denser); saturation; brightness.

### 6.16 Center Light · `center_light` (p.290)
- `center` (x, y) 0..1 (0.5, 0.5) with a "place centre" tool; `shape` 0..100 (0 circle); `center_size` 0..100 (50);
  `center_brightness` −100..100 (20); `border_brightness` −100..100 (−50).
- Looks: 01 Lighten Center · 02 Darken Center (center −30, border +25) · 03 Spotlight (size 30, center 35, border −70).
- Algorithm: `r = R(centre, size, shape)`; `L' = L + 0.4·(tc·(1 − r) + tb·r)`; `setL`.

### 6.17 Detail Boost · `detail_boost` (p.290)
- `detail` 0..100 (40); `contrast` −100..100 (0); `saturation` −100..100 (0); `radius` Small | Normal | Large (Normal).
- Looks: 01 Normal · 02 Fine Detail (Small, 60) · 03 Big Structures (Large, 50) · 04 Extreme (Normal, 85, saturation −20).
- Algorithm on Oklab L: `base = guided_filter(L, r, 0.02)` with r = 1 %, 3 %, 6 % of S; `det = L − base`;
  `L' = 0.5 + (base − 0.5)·(1 − 0.4·td) + (1 + 2·td)·det`; then contrast and saturation.

### 6.18 Duotone · `duotone` (p.291)
- `hue` 0..360° (35); `color_saturation` 0..100 (50); `blur` 0..100 (30); `original_color` 0..100 (30);
  `contrast` −100..100 (0).
- Looks: 01 Warm Duotone · 02 Blue (hue 215) · 03 Soft Rose (hue 345, blur 60) · 04 Green Print (hue 100, original 0).
- Algorithm: `g = Y(p)` (after contrast); `c = hue_rgb(h, tcs)`; `d = overlay(g, c)`; glow
  `d = lerp(d, screen(d, blurE(d, 2 %)), 0.5·tb)`; `out = lerp(d, setL(p, L(d)), to)`.

### 6.19 Skin Smoothing · `skin` (p.291)
- `skin_color` (Oklab a, b; default = orange skin tone `hue_rgb(25°, 0.45)`), set with a colour picker (radius 1..50 px, 5);
  `color_reach` 0..100 (25); `small_details` 0..100 (50); `medium_details` 0..100 (50); `large_details` 0..100 (0).
- Looks: 01 Natural · 02 Strong (75, 75, 20) · 03 Light (30, 20, 0).
- Algorithm: `w = exp(−(Δab/σ)²)`, `σ = 0.015 + 0.06·reach`, times `smooth(0.02, 0.05, C)`;
  bands `b1 = blurE(p, 0.15 %)`, `b2 = blurE(p, 0.6 %)`, `b3 = blurE(p, 2 %)`; `d1 = p − b1`, `d2 = b1 − b2`, `d3 = b2 − b3`;
  `out = p − w·(t1·d1 + t2·d2 + t3·d3)`. Works on any subject, not only people (p.292).

### 6.20–6.23 Film Looks · `film_faded`, `film_modern`, `film_toy`, `film_early` (pp. 292–293)
One shared model (`filters/film_look.rs`) with a film table per family (`presets/films.rs`):
- `film` (list of the family), `strength` 0..100 (100); **Film details** (advanced, collapsed): `gamma_r/g/b` 0.5..2.0,
  `lift` 0..0.3, `contrast` −100..100, `saturation` −100..100, `shadow_tint` hue 0..360 + amount 0..100,
  `highlight_tint` hue + amount, `fade` 0..100, `grain` 0..100, `grain_size` 0.5..3, `vignette` −100..0.
  Choosing a film loads its details; editing a detail makes a custom film ("define your own film types", p.292).
  For Faded, `fade` is also shown as a main slider (p.292).
- Algorithm: per-channel `x^γ`, then `lift + (1 − lift)·x`; contrast (shared curve on L); saturation;
  split tint `softlight` with `hue_rgb(h_s)` weighted `amount·wS` and `hue_rgb(h_h)` weighted `amount·wH`;
  fade lifts blacks `x' = fade·0.25 + (1 − fade·0.25)·x`; grain = shared grain engine (colour grain: three independent
  seeds, 30 % chroma); vignette = shared vignette (circle, size 70). `out = lerp(p, film(p), strength)`.
- Film tables (γR γG γB / lift / contrast / saturation / shadow tint h·amt / highlight tint h·amt / fade / grain):

| Family | Film | Values |
|---|---|---|
| Faded | Faded 1 | 1.00 1.00 1.05 / 0.06 / −20 / −30 / 200·15 / 40·15 / 45 / 15 |
| | Faded 2 Warm | 0.95 1.00 1.10 / 0.08 / −25 / −25 / 30·10 / 45·25 / 55 / 20 |
| | Faded 3 Cool | 1.05 1.00 0.95 / 0.05 / −15 / −35 / 210·25 / 180·10 / 40 / 15 |
| | Faded 4 Green | 1.05 0.95 1.05 / 0.07 / −20 / −30 / 140·20 / 60·15 / 50 / 20 |
| Modern | Neg 100 Fine | 1.00 1.00 1.00 / 0.01 / 5 / 5 / —·0 / —·0 / 0 / 5 |
| | Neg 160 Portrait | 0.98 1.00 1.04 / 0.02 / −10 / −10 / 200·5 / 30·8 / 5 / 8 |
| | Neg 200 Everyday | 0.96 1.00 1.06 / 0.02 / 5 / 10 / 220·6 / 40·10 / 0 / 12 |
| | Neg 400 Vivid | 0.97 1.00 1.03 / 0.02 / 15 / 20 / —·0 / 45·6 / 0 / 20 |
| | Neg 800 Night | 1.00 0.98 0.96 / 0.03 / 10 / 5 / 180·10 / 35·10 / 5 / 35 |
| | Slide 50 Vivid | 1.02 0.98 1.00 / 0.00 / 30 / 40 / 230·8 / —·0 / 0 / 5 |
| | Slide 100 Natural | 1.00 1.00 1.00 / 0.00 / 20 / 15 / 220·5 / —·0 / 0 / 6 |
| | Slide 64 Warm | 0.94 1.00 1.08 / 0.00 / 25 / 20 / —·0 / 40·12 / 0 / 8 |
| | Slide 400 Push | 1.00 1.00 0.96 / 0.01 / 35 / 10 / 200·12 / 50·8 / 0 / 25 |
| | Cine 250 Daylight | 1.00 1.00 1.00 / 0.03 / −5 / −5 / 190·10 / 35·10 / 10 / 15 |
| | Cine 500 Tungsten | 1.06 1.00 0.92 / 0.03 / −5 / −10 / 200·15 / 30·5 / 10 / 22 |
| | Instant Color | 0.95 1.00 1.05 / 0.06 / −15 / −15 / 170·15 / 50·15 / 25 / 10 |
| Toy Camera | Toy 1 | 1.05 0.95 1.10 / 0.04 / 30 / 35 / 180·20 / 50·25 / 10 / 25 (vignette −50) |
| | Toy 2 Cross | 1.15 0.90 1.20 / 0.05 / 35 / 30 / 160·30 / 55·20 / 5 / 25 (vignette −60) |
| | Toy 3 Pastel | 0.95 1.00 1.05 / 0.10 / −10 / 10 / 300·15 / 60·20 / 40 / 20 (vignette −35) |
| | Toy 4 Red | 0.90 1.05 1.10 / 0.04 / 25 / 25 / 330·15 / 20·25 / 10 / 30 (vignette −55) |
| | Toy 5 Leak | 0.95 1.00 1.10 / 0.06 / 20 / 20 / 200·10 / 25·35 / 15 / 25 (vignette −45) |
| Early Color | Early 1 | 0.95 1.00 1.15 / 0.04 / 10 / −20 / 190·10 / 45·20 / 20 / 20 |
| | Early 2 Two-Strip | 1.00 1.05 1.40 / 0.03 / 15 / −35 / 180·25 / 20·20 / 15 / 20 |
| | Early 3 Warm Print | 0.90 1.00 1.20 / 0.06 / 0 / −30 / 30·10 / 40·30 / 30 / 25 |
| | Early 4 Magenta Shift | 0.92 1.10 1.10 / 0.05 / 5 / −25 / 320·15 / 340·15 / 25 / 20 |
| | Early 5 Cyan Shift | 1.12 0.98 0.95 / 0.05 / 5 / −25 / 190·20 / 180·10 / 20 / 20 |
| | Early 6 Faded Album | 0.95 1.02 1.15 / 0.10 / −20 / −45 / 40·10 / 45·25 / 50 / 25 |

  (`—·0` = no tint.) Looks of each family = its films (look 01 = first row).

### 6.24 Film Grain · `film_grain` (p.294)
- `grain_per_pixel` 0..500 (300; 500 = finest); `hardness` 0..100 (40); `color_grain` 0..100 (0).
- Looks: 01 Fine · 02 Medium (150) · 03 Coarse (60, hardness 60) · 04 Color Grain (200, color 60).
- Algorithm: the shared "original grain" engine of `azo-core` (Silverazo §6.7) applied to Oklab L; with `color_grain`,
  add independent grain to a and b scaled `0.3·tc`.

### 6.25 Grain Profiles · `grain_profiles` (pp. 294–295)
- `profile` Original (none) + the shared generic profile list of `azo-core` (Silverazo's B&W list) + 8 colour
  profiles added to the shared table in phase 0: "Color Neg 100", "Color Neg 200", "Color Neg 400", "Color Neg 800",
  "Color Neg 1600", "Slide 50", "Slide 100", "Slide 400" (Original); `intensity` 0..200 % (100); `grain_size` 0.25..4.0 (1.0).
- The grain menu previews on hover (p.295). Grain only, no colour or contrast change (p.295).
- Looks: 01 Color Neg 400 · 02 Slide 100 · 03 Color Neg 1600.
- Algorithm: shared profile grain on Oklab L; colour profiles add chroma grain at 30 %.

### 6.26 Fog · `fog` (p.296)
- `fog` 0..100 (40); `blur` 0..100 (50); `fog_brightness` 0..100 (85); `fog_hue` 0..360° + `fog_tint` 0..100 (0).
- Looks: 01 Morning Fog · 02 Dense (fog 70, blur 70) · 03 Blue Mist (tint 20, hue 210).
- Algorithm (linear): `B = blurLin(p, (0.5 + 4·tb) %)`; fog colour `f = lin(lerp(grey(fb), hue_rgb(h, 0.5), tt))`;
  `out = lerp(p, lerp(B, f, 0.4), tf)`.

### 6.27 Foliage · `foliage` (p.296)
- `method` 1 Enhance | 2 Deepen | 3 Golden (1); `foliage` 0..100 (50); `leaf_colors` 0..100 (50).
- Looks: one per method (3).
- Algorithm: `w = F(p)·tf`. Method 1: `sat(1 + 0.8·w)`, `L + 0.05·w`; 2: `sat(1 + 0.5·w)`, `L − 0.10·w`;
  3: hue shift toward 70° by `30°·w`. `leaf_colors` moves hue by `(tl − 0.5)·20°·w` (toward yellow-green or blue-green).

### 6.28 Portrait Glow · `portrait_glow` (p.297)
- `glow` 0..100 (50); `saturation` −100..100 (0); `glow_warmth` −100..100 (0); `softness` 0..100 (40).
- Looks: 01 Soft Glow · 02 Warm Glow (warmth 40) · 03 Dreamy (glow 75, softness 70, saturation −20).
- Algorithm (linear): `B = blurLin(p, (0.5 + 2.5·ts) %)`; `g = screen(p, B)`; `out = lerp(p, softlight(g, B), tg)`;
  then `warm(tw)` and saturation.

### 6.29 Global Adjustments · `global` (pp. 298–300)
- `brightness`, `contrast`, `saturation`, `structure`, `shadow`, `warmth`, `red`, `green`, `blue` −100..100 (0);
  `hue` −180..180° (0).
- Looks: 01 Neutral · 02 Pop (contrast 25, saturation 20, structure 15) · 03 Matte (contrast −20, shadow 30, saturation −15).
- Algorithm: brightness (shared, Oklab L); contrast (shared curve on L, plus `sat(1 + 0.3·tc)`: flatter and less
  saturated to the left, punchier to the right, p.299); saturation `sat(1 + ts)` (−100 = grey); structure (shared,
  Silverazo's structure on L); shadow (shared shadows tone slider); warmth `warm(tw)`;
  red/green/blue: channel gain `1 + 0.25·t` on that channel (left = toward its complement), then luma restored;
  hue: rotate Oklab hue by θ (the sky's blue goes magenta to the right, green to the left, p.300).

### 6.30 Graduated Color · `grad_color` (p.300)
- `color` Blue Sky | Tobacco | Orange | Sunset | Green | Magenta | Coral | Gray (Blue Sky); `strength` 0..100 (50);
  `blend` 0..100 (50); `shift` −100..100 (0); `rotation` −180..180° (0).
  Colours (hue, saturation): Blue Sky (210, 0.6), Tobacco (30, 0.55), Orange (25, 0.8), Sunset (15, 0.7),
  Green (110, 0.5), Magenta (310, 0.5), Coral (5, 0.55), Gray (0, 0).
- Looks: one per colour (8).
- Algorithm (glass filter = multiply): `c = hue_rgb(h, s)/max(channel)` (brightest channel = 1);
  `out = lerp(p, p·c, ts·G)`.

### 6.31 Graduated Fog · `grad_fog` (p.300)
- `fog` 0..100 (50), `blur` 0..100 (50), `blend`, `shift`, `rotation` as §6.30.
- Looks: 01 Upper Fog · 02 Ground Fog (rotation 180) · 03 Light (fog 25).
- Algorithm: the Fog result of §6.26 mixed by `G`.

### 6.32 Graduated ND · `grad_nd` (p.301)
- `upper` −100..100 (−50); `lower` −100..100 (0); `blend`, `shift`, `rotation` as §6.30.
- Looks: 01 Darken Sky · 02 Strong (upper −80) · 03 Darken Foreground (upper 0, lower −50).
- Algorithm (linear, keeps colour): `out = p · 2^(1.5·(tu·G + tl·(1 − G)))`.

### 6.33 Graduated Custom · `grad_custom` (p.301)
- `upper_hue` 0..360° (215), `upper_strength` 0..100 (40), `lower_hue` (40), `lower_strength` 0..100 (0);
  `blend`, `shift`, `rotation`.
- Looks: 01 Blue Top · 02 Blue/Amber (lower 30) · 03 Purple Top (hue 280).
- Algorithm: multiply like §6.30 with the upper colour weighted `G` and the lower colour weighted `1 − G`.

### 6.34 Halation · `halation` (pp. 302–303)
- `intensity` 0..100 (0), `spread` 0..100 (0), `sensitivity` 0..100 (0); advanced: `blur` 0..100 (0), `glow` 0..100 (0);
  `colorization` bool (false) + `hue` 0..360° (10).
- Looks (01 is applied when the filter is added, p.303): 01 Classic (24, 22, 76; blur 0, glow 0; colorization on, hue 342) ·
  02 Soft Bloom (53, 44, 23; blur 30, glow 14; on, 360) · 03 Green Halo (50, 64, 7; blur 53, glow 33; on, 123) ·
  04 Off (all 0).
- Algorithm (linear): threshold `th = 0.95 − 0.75·tsen` (0 ⇒ only the brightest pixels, p.303);
  `m = smooth(th, th + 0.1, Y)`; `H = blurLin(m·p, (0.2 + 6·tsp) %)`; edge softness `H = lerp(H, blurLin(H, 2σ), tb)`;
  tint `k = colorization ? hue_rgb(h, 0.8) : (1.0, 0.35, 0.2)`; gain `0.5 + 1.5·tg`;
  `out = 1 − (1 − p)(1 − ti·gain·H·k)` (screen in linear).

### 6.35 HSL · `hsl` (pp. 304–310)
- Channels: Global + Red, Orange, Yellow, Green, Cyan, Blue, Purple, Magenta (p.305). Per colour channel: `hue`
  −100..100 (0) (= ±30°), `saturation` −100..100 (0), `luminance` −100..100 (0), `uniformity` −100..100 (0), and a hue
  range trapezoid `[a, b, c, d]` (degrees, default centre ±15° flat, ±30° fall-off; Red 0, Orange 30, Yellow 60,
  Green 120, Cyan 180, Blue 240, Purple 270, Magenta 300). Global: `hue` −180..180°, `saturation` −100..100,
  `vibrancy` −100..100 (all 0). `picker_radius` 1..50 px (5) (p.307).
- Looks: 01 Neutral · 02 Blue Sky (Blue sat 30, lum −20) · 03 Warm Skin (Orange hue −10, sat −10, uniformity 40) ·
  04 Muted Greens (Green sat −40, Yellow sat −20) · 05 Vibrant (global vibrancy 40).
- Algorithm: HSV hue `h` for weights; `w_c = trapezoid_c(h)·smooth(0.05, 0.2, s)`; in Oklab: hue
  `h' = h + Σ w_c·(Δh_c + u_c·(centre_c − h))` (uniformity > 0 pulls hues toward the channel centre, < 0 pushes away);
  chroma `C' = C·(1 + Σ w_c·ts_c)`; lightness `L' = L + Σ w_c·0.2·tl_c·(C/0.15 clamped to 1)` (keeps saturation, p.306).
  Global: hue rotation, `sat(1 + ts)`, vibrancy as §6.5.
- UI (pp. 305–309): colour tiles (selected = white border; a white dot under every tile that has edits; any number of
  channels may be edited; clicking a tile selects it); the Saturation and Luminance bars take the channel colour; hue
  range scale = flat colour wheel with the two dotted range limits (upper handles) and the fall-off (lower handles);
  **chain** button (default on): upper handles move symmetrically and so do lower handles; off: each handle alone.
  Colour picker (radius slider): click in the image → selects the nearest channel and centres its range on the picked
  hue. Picking switches from Global to channel mode (p.310). Luminance and Uniformity are hidden for Global; Vibrancy only
  for Global. Reuse the trapezoid widget of the shared colour mask (`azo-ui`).

### 6.36 High Key · `high_key` (p.310)
- `brightness` 0..100 (50); `contrast` −100..100 (−30); `saturation` −100..100 (−20); `black_protection` 0..100 (30).
- Looks: 01 Standard · 02 Bright (brightness 75) · 03 Soft (brightness 40, contrast −50).
- Algorithm (Oklab L): `L1 = 1 − (1 − L)^(1 + 2·tb)`; contrast (shared curve); `L2 = lerp(L1, L, tp·(1 − smooth(0, 0.25, L)))`;
  saturation.

### 6.37 Image Borders · `borders` (p.311)
- Shared with Silverazo (`azo-core`, Silverazo §6.12): `border_id` (the shared border types), `size`, `spread`, `style`, `vary_style` seed.
  Border colour (new, shared): Black | White (Black). No blend menu.
- Looks: the shared border types.

### 6.38 Autumn Warmth · `autumn` (p.311)
- `method` 1 Gold | 2 Amber | 3 Red (1); `strength` 0..100 (50); `saturation` −100..100 (10).
- Looks: one per method.
- Algorithm: `w = F(p)·ts`; hue → target (60°, 40°, 20°) by `min(1, w)·|Δh|`; `sat(1 + 0.3·w + tsat·w)`.

### 6.39 Infrared · `infrared` (p.312)
- `method` 1 B&W IR | 2 B&W IR Glow | 3 Color IR Classic | 4 Color IR Red Foliage | 5 Color IR Gold (1);
  `brightness` −100..100 (0); `contrast` −100..100 (0); `glow` 0..100 (method 2: 40, else 0); `strength` 0..100 (100).
- Looks: one per method (5).
- Algorithm: IR proxy `ir = clamp01(0.20 r + 1.40 g − 0.60 b + 0.6·F(p))` (foliage bright, sky dark).
  Methods 1–2: grey `ir` (2 adds glow: `screen(ir, blurE(ir, 1.5 %))·tg`). Methods 3–5: channel mixing to false colour:
  3 `(ir, r, g)`, 4 `(max(ir, r), 0.6 g, 0.8 b + 0.2 ir)`, 5 `(ir, 0.85·ir + 0.15 g, b)`. Then brightness/contrast;
  `out = lerp(p, result, tst)`.

### 6.40 Paper & Ink · `paper_ink` (p.313)
- `style` 1..6 (1); `strength` 0..100 (60); `brightness` −100..100 (0); `contrast` −100..100 (0).
  Styles (shadow ink hue·sat / paper hue·sat): 1 Warm Paper (30·0.30 / 45·0.12), 2 Cool Paper (220·0.30 / 200·0.08),
  3 Brown Ink (25·0.45 / 40·0.10), 4 Blue Ink (225·0.45 / 50·0.08), 5 Green Ink (140·0.35 / 60·0.10), 6 Plum (300·0.35 / 35·0.10).
- Looks: one per style.
- Algorithm: `g = Y(p)`; `toned = lerp(hue_rgb(hs, ss)·g·2, mix(white, hue_rgb(hp, sp), 0.5), g)` with `setL(·, L(p))`;
  keep 30 % of the original chroma; `out = lerp(p, toned, tst)`.

### 6.41 Levels & Curves · `curves` (p.313)
- Shared with Silverazo (`azo-core`, Silverazo §6.5, shared chapter pp. 129–130): curve modes RGB, R, G, B; anchor
  points; levels shadows/midtones/highlights; double-click an anchor removes it; reset. RGB applies the master curve to
  all three channels; R/G/B to one channel. Uses the shared widget.
- Looks: 01 Linear · 02 Gentle S · 03 Strong S · 04 Matte (black lifted to 0.08) · 05 Warm (R up, B down at mid).

### 6.42 Low Key · `low_key` (p.314)
- `darkness` 0..100 (50); `contrast` −100..100 (−20); `saturation` −100..100 (−20); `highlight_protection` 0..100 (40).
- Looks: 01 Standard · 02 Dark (darkness 75) · 03 Moody (darkness 60, contrast 20, saturation −40).
- Algorithm: mirror of §6.36: `L1 = L^(1 + 2·td)`; contrast; `L2 = lerp(L1, L, tp·smooth(0.75, 1, L))`; saturation.

### 6.43 Night Look · `night` (p.315)
- `blur` 0..100 (30); `contrast` 0..100 (40); `brightness` −100..100 (−40); `color` Neutral | Blue | Green | Violet | Amber
  (Blue); `color_strength` 0..100 (60).
- Looks: one per colour.
- Algorithm: `q = lerp(p, blurLin(p, 1.5 % · tb), tb)` (reduces detail, p.315); contrast (shared curve, `tc`);
  brightness; `sat(q, 0.5)`; tint `softlight(q, hue_rgb(hue(color), 0.6))` by `tcs` (Neutral = no tint).

### 6.44 Muted Morning · `muted_morning` (p.315)
- `color` Neutral | Green | Brown | Violet (Neutral); `grain` 0..100 (30); `brightness` −100..100 (0);
  `contrast` −100..100 (−30); `saturation` −100..100 (−40); `softness` 0..100 (30).
- Looks: one per colour.
- Algorithm: `q = lerp(p, blurLin(p, 1 %), 0.5·ts)`; contrast; saturation; tint `softlight` with the colour at 30 %;
  brightness; grain = shared engine at `0.5·tg`.

### 6.45 Old Photo · `old_photo` (p.316)
- `style` 1 Sepia Print | 2 Silver Print | 3 Salt Print | 4 Early Color | 5 Faded Color | 6 Yellowed Color (1);
  `strength` 0..100 (80); `fade` 0..100 (40); `grain` 0..100 (30); `vignette` 0..100 (30).
- Looks: one per style.
- Algorithm: styles 1–3 = shared toning (`azo-core`) on `Y(p)` with the toning ids `sepia1` / `platinum` / `antique`;
  styles 4–6 = film model of §6.20 with fixed values (Early 1, Faded 1, Early 3 Warm Print). Then fade (lift),
  shared grain, shared vignette (amount `−tv`). `out = lerp(p, result, tst)`.

### 6.46 Paper Toner · `paper_toner` (p.316)
- `toner` (the shared toning list of `azo-core`, from Silverazo: Sepia 1/2, Warm Paper, Selenium 1/2, Cyanotype,
  Gold, Copper, Platinum, Coffee, Split Cool/Warm, Split Warm/Cool, Antique, Tea, Blue Steel, Rose, Olive) (Sepia 1); `strength` 0..100 (60).
- Looks: one per toning id.
- Algorithm: converts to B&W first (`Y(p)`, or the input if it is already grey; the guide recommends adding Black & White
  before it, p.316), then the shared toning engine. `out = lerp(p, toned, tst)`.

### 6.47 Pastel · `pastel` (p.317)
- `strength` 0..100 (50); `brightness` 0..100 (30); `saturation` −100..100 (−40); `softness` 0..100 (40).
- Looks: 01 Pastel · 02 Airy (brightness 50, saturation −55) · 03 Soft Color (saturation −20, softness 60).
- Algorithm: `q = lerp(p, screen(p, blurLin(p, 1 %)), 0.6·tso)`; `L' = L + 0.3·tb·(1 − L)`; flatten contrast 30 %;
  saturation; `out = lerp(p, q, tst)`.

### 6.48 Style Toner · `style_toner` (p.317)
- `style` 1 Cool Steel | 2 Warm Gold | 3 Cyan Print | 4 Sepia Color | 5 Rose | 6 Teal Orange (1); `variation` 1..4 (2);
  `strength` 0..100 (60).
  Style = shadow hue, highlight hue, saturation factor, contrast: 1 (220, 200, 0.8, +10), 2 (30, 50, 1.0, +5),
  3 (190, 190, 0.6, +15), 4 (30, 40, 0.7, 0), 5 (330, 20, 0.9, −5), 6 (190, 30, 1.1, +10).
  Variation 1..4 → tint amount 0.15, 0.25, 0.35, 0.45.
- Looks: one per style.
- Algorithm: split tint (as the film model) + `sat(k)` + contrast; `out = lerp(p, result, tst)`.

### 6.49 Polarizer · `polarizer` (p.318)
- `strength` 0..100 (50); `rotation` 0..180° (90).
- Looks: 01 Standard · 02 Strong (80) · 03 Light (25).
- Algorithm: target hue `ht = 210 + (rotation − 90)·0.5`; sky mask `w = Wh(h; ht, 60°, 30°)`;
  `L' = L − 0.35·t·w·L`; chroma `C·(1 + 0.6·t·w)`; contrast elsewhere: shared curve `k = 0.2·t·(1 − w)`.

### 6.50 Instant Transfer · `instant_transfer` (p.318)
- `color_shift` 0..100 (50); `fade` 0..100 (40); `saturation` −100..100 (−40); `contrast` −100..100 (−20);
  `texture` 0..100 (30); `border` bool (true). No blend menu.
- Looks: 01 Standard · 02 Washed (fade 60, saturation −60) · 03 No Border (border off).
- Algorithm: fade lift; saturation; contrast; split tint shadows cyan (190) / highlights warm (40), amount `0.3·tcs`;
  mottling `± 0.05·tt` value noise at 3 % scale on L; border = shared Image Borders type 7, size 25 (when `border`).

### 6.51 Smart Contrast · `smart_contrast` (p.319) — `needs_stats`, not plug-in safe
- `cast` 0..100 (0); `contrast` 0..100 (0); `dynamic` 0..100 (0).
- Looks: 01 Auto (cast 30, contrast 40, dynamic 30) · 02 Contrast Only (contrast 50) · 03 Detail (dynamic 60).
- Stats: mean Oklab a, b of pixels with 0.2 < L < 0.8 and C < 0.1; L percentiles 0.5 % and 99.5 %.
- Algorithm: subtract `tc·(ā, b̄)` from a, b; levels from the percentiles to 0..1 mixed by `tco`;
  dynamic = §6.17 detail with r = 3 %, amount `td`.

### 6.52 Reflector · `reflector` (p.319)
- `light` Gold | Soft Gold | Silver (Soft Gold); `strength` 0..100 (50); `falloff` 0..100 (50); `source` (x, y) (0.15, 0.5)
  placed on the image; `angle` 0..360° (0).
- Looks: one per light.
- Algorithm (linear): distance along the light direction from the source `d` (units of S); `m = 1 − smooth(0, 0.2 + 0.8·tf, d)`;
  shadow weight `wS(L)^0.5`; colour Gold (1.0, 0.85, 0.55), Soft Gold (1.0, 0.92, 0.75), Silver (0.95, 0.97, 1.0);
  `out = p + 0.5·ts·m·wS^0.5·c·(1 − p)`.

### 6.53 Remove Color Cast · `remove_cast` (p.320) — `needs_stats` in Auto mode
- `mode` Auto | Picked (Auto); `picked` Oklab (a, b) set with a colour picker (radius 1..50 px, 5); `strength` 0..100 (100);
  `brightness` −100..100 (0).
- Looks: 01 Auto · 02 Half (strength 50).
- Algorithm: cast `(ca, cb)` = Auto: mean a, b of pixels with C < 0.08; Picked: the picked colour's a, b.
  `a −= t·ca·(1 − C/0.3)`, `b −= t·cb·(1 − C/0.3)` (clamped ≥ 0 factor), then brightness.
  In the wasm plug-in only Picked mode is available.

### 6.54 Selective Tones · `selective_tones` (p.321)
- Shared with Silverazo (`azo-core`, Silverazo §6.4): `highlights`, `midtones`, `shadows`, `blacks` −100..100 (0), on Oklab L.
- Looks: 01 Neutral · 02 Open Shadows (shadows 40, highlights −30) · 03 Punchy (highlights 20, blacks −20).

### 6.55 Skylight · `skylight` (p.322)
- `strength` 0..100 (25).
- Looks: 01 Standard · 02 Strong (60).
- Algorithm (linear): `p·lerp(1, (1.04, 1.00, 0.88), t)`; reduce dominant blue `b −= 0.15·t·max(0, b − max(r, g))`;
  restore luminance.

### 6.56 Solarization · `solarize` (p.322)
- `method` Color | B&W (Color); `threshold` 0..100 (50); `strength` 0..100 (60); `saturation` −100..100 (0).
- Looks: 01 Color · 02 B&W · 03 Low Threshold (30) · 04 High Threshold (70).
- Algorithm: per channel (or on `Y` for B&W) `x' = x < th ? x : 1 − x` with a 0.05 smooth transition; stretch by
  `1 / max(th, 1 − th)`; `out = lerp(p, x', ts)`; saturation.

### 6.57 Sunlight · `sunlight` (p.323)
- `light_strength` 0..100 (50); `temperature` 0..100 (50); `brightness` −100..100 (0); `contrast` −100..100 (10);
  `saturation` −100..100 (10).
- Looks: 01 Sunny · 02 Golden Hour (temperature 80) · 03 Bright Day (light 70, temperature 40).
- Algorithm: `warm(p, 0.6·tt·(0.4 + 0.6·wH))`; `L' = L + tl·(0.2·wM + 0.15·wH)`; contrast; saturation; brightness.

### 6.58 Texture Contrast · `texture_contrast` (p.324)
- `highlights`, `midtones`, `shadows` 0..100 (30); `saturation` −100..100 (0); `type` Standard | Strong | Fine | Soft (Standard).
- Looks: one per type.
- Algorithm (Oklab L): σ Standard 1.5 %, Strong 1.5 % with gain 2, Fine 0.5 %, Soft 3 % with gain 0.6;
  `det = L − blur(L, σ)`; `L' = L + 2·gain·(th·wH + tm·wM + ts·wS)·det`; saturation.

### 6.59 Vignette · `vignette` (p.324)
- Shared with Silverazo (`azo-core`, Silverazo §6.10): `amount`, `shape`, `size`, `center`. Applied as a luminance
  multiplier in linear light (keeps hue). No blend menu.
- Looks: the shared vignette presets.

### 6.60 Blur Vignette · `blur_vignette` (p.325)
- `strength` 0..100 (50); `transition` 0..100 (50); `size` 0..100 (50); `shape` 0..100 (0); `center` (0.5, 0.5).
  No blend menu.
- Looks: 01 Standard · 02 Strong (80) · 03 Small Centre (size 30).
- Algorithm: `r = R(centre, size, shape)` with transition; `B = blurLin(p, (0.5 + 4.5·ts) %)`; `out = lerp(p, B, r)`.

### 6.61 Lens Vignette · `lens_vignette` (p.326)
- `amount` −100..100 (−40); `size` 0..100 (50); `shape` 0..100 (0); `center` (0.5, 0.5). No blend menu.
- Looks: 01 Classic · 02 Strong (−70) · 03 Light Edge (+30).
- Algorithm (linear): `f = cos⁴(atan(ρ·k))` with ρ the normalised distance from the centre and k from size;
  `out = p·(1 + ta·(1 − f)·1.5)` clamped; positive amount brightens.

### 6.62 White Balance · `white_balance` (p.327)
- `picked` linear RGB of the sampled area or none (none); `picker_radius` 1..50 px (5); `temperature` −100..100 (0).
- Looks: 01 Neutral.
- UI: pipette button; cursor becomes a dropper with a circle of the radius; clicking a neutral area neutralises it;
  clicking a coloured area introduces the opposite cast; clicking again replaces the sample (p.328).
- Algorithm (linear): gains `Y(c)/c` per channel normalised to keep luminance; then `warm(tt)`.

### 6.63 White Cleaner · `white_cleaner` (p.328)
- `strength` 0..100 (50); `threshold` 0..100 (60); `reach` 0..100 (30).
- Looks: 01 Standard · 02 Strong (80) · 03 Bright Only (threshold 80).
- Algorithm (tile-safe, no stats): `w = smooth(tth, 1, L)·(1 − smooth(0.02 + 0.1·tr, 0.06 + 0.2·tr, C))`;
  `a·(1 − ts·w)`, `b·(1 − ts·w)`. Other colours are untouched (p.328).

---

## 7. Local adjustments (pp. 74–128, p.330)

Each filter instance has its **own** list of local adjustments. They control **where** the filter applies: the
per-pixel opacity of that filter (p.330). There are no other local sliders.

### 7.1 Tools
The full Silverazo set through `azo-ui` + `azo-core` + `azo-ai`: Object Selection AI, Area Selection AI, Control Point,
Control Line, Control Polygon, Luminosity Mask, Color Mask, Depth Mask AI, Import Masks… Same placement rules, same
mask maths (Silverazo §7.2–7.4), same management UI (Silverazo §7.7: list, master/row checkboxes, rename, invert,
duplicate, link, copy/paste, overlays, on-image sliders, colour picker, right-click menu, Delete key).

### 7.2 Sliders
- Common (black handles, p.330): Size, **Lm** (luminance), **Chr** (chrominance), **Df** (diffusion) for points;
  **Fe** (feather) for polygons and AI masks.
- Filter slider (white handle): **Op** (opacity) 0..100 %, default 100. Neutral variant (Alt-click): Op 0.

### 7.3 Opacity field
For filter f with global opacity `o_g = f.opacity/100` and enabled adjustments i (weights `w_i` from Silverazo §7.2–7.4,
opacity values `o_i`):

`opacity_field(x) = clamp01(o_g + Σ_i w_i(x)·(o_i − o_g) / max(1, Σ_i w_i(x)))`

So a point with Op 100 on a filter whose global opacity is 0 shows the filter only there; a neutral point (Op 0)
protects an area. Invert uses `1 − w`. The field is computed at the filter's input resolution (proxy or tile) like
Silverazo's parameter fields.

- The "Add Local Adjustment" button sits at the bottom of every filter section (p.270). Selecting a filter's adjustment
  shows only that filter's dots in the view.
- Reset on the section header deletes the filter's adjustments; Alt+reset keeps them (§4).

---

## 8. Presets, filters list, looks, history

### 8.1 Built-in presets
Presets are whole stacks. 40 presets numbered **000–039**, in categories (a preset may be in several):
Basic Adjustments 9 · Architecture 5 · Color 9 · Contrast 7 · Creative 11 · Landscape 9 · Portrait 6 · Vintage 7 ·
Black & White 5 ("Basic" in the table = Basic Adjustments). "All Built-in" lists all 40. Recipe notation: `filter(look)` or `filter{param: value, …}`, stacked
left to right; `@mode:mix` sets the blend mode and mix (default Normal:100).

| # | Name | Categories | Recipe |
|---|---|---|---|
| 000 | Neutral | all | empty stack |
| 001 | Clean Pop | Basic, Color | smart_contrast(01) + vibrance_warmth(01) |
| 002 | Natural Boost | Basic, Landscape | global(02) + detail_boost{detail: 25} |
| 003 | Bright & Airy | Basic, Portrait | high_key{brightness: 30} + pastel(03) |
| 004 | Gentle Contrast | Basic, Contrast | pure_contrast(02) + selective_tones(02) |
| 005 | True Color | Basic, Color | remove_cast(01) + white_cleaner(01) |
| 006 | Warm Day | Basic, Color | white_balance{temperature: 25} + sunlight(01) |
| 007 | Cool Day | Basic, Color | light_balance(02) + global{saturation: 10} |
| 008 | Clear Air | Basic, Landscape | haze(01) + vibrance_warmth(01) |
| 009 | City Lines | Architecture, Contrast | detail_boost(02) + pure_contrast(01) + grad_nd(01) |
| 010 | Concrete | Architecture | bleach_bypass(02) + texture_contrast(Fine) |
| 011 | Glass & Steel | Architecture, Color | color_grading(03) + texture_contrast(Standard) |
| 012 | Night Facade | Architecture, Creative | night(Blue) + halation(02) @Screen:60 |
| 013 | Old Town | Architecture, Vintage | film_early(Early 3 Warm Print) + vignette(lens_darken_soft) |
| 014 | Teal & Orange | Color, Creative | color_grading(03) + global{contrast: 15} |
| 015 | Golden Hour | Color, Landscape | sunlight(02) + grad_color(Tobacco) |
| 016 | Forest Light | Color, Landscape | foliage(01) + color_grading(02) |
| 017 | Autumn Road | Color, Landscape | autumn(02) + detail_boost{detail: 30} |
| 018 | Deep Sky | Landscape, Contrast | polarizer(02) + grad_nd(02) |
| 019 | Misty Valley | Landscape, Creative | grad_fog(01) + color_grading(05) |
| 020 | Big Drama | Contrast, Creative | deep_contrast(02) + texture_contrast(Strong) + lens_vignette(02) |
| 021 | Hard Light | Contrast | pure_contrast(03) + bleach_bypass(01) @Overlay:50 |
| 022 | Fine Detail | Contrast | detail_boost(02) + selective_tones(03) |
| 023 | Soft Portrait | Portrait | skin(01) + portrait_glow(01) + vibrance_warmth(03) |
| 024 | Glow Portrait | Portrait, Creative | portrait_glow(03) + soft_focus(01) @Multiply:20 |
| 025 | Studio Clean | Portrait, Basic | white_cleaner(01) + skin(03) + pure_contrast(02) |
| 026 | Window Light | Portrait | reflector(Soft Gold) + center_light(01) |
| 027 | Low-Key Portrait | Portrait, Contrast | low_key(03) + center_light(01) |
| 028 | Faded Summer | Vintage, Creative | film_faded(Faded 2 Warm) + halation(01) |
| 029 | Toy Camera | Vintage, Creative | film_toy(Toy 1) |
| 030 | Seventies | Vintage | film_early(Early 6 Faded Album) + film_grain(02) |
| 031 | Instant Memory | Vintage | instant_transfer(01) |
| 032 | Cross Street | Vintage, Creative | cross_process(N1) + lens_vignette(01) |
| 033 | Old Album | Vintage, Black & White | old_photo(Sepia Print) |
| 034 | Infrared Dream | Creative, Landscape | infrared(Color IR Classic) + portrait_glow(01) @Screen:40 |
| 035 | Duotone Blue | Creative, Black & White | duotone(02) + texture_contrast(Soft) |
| 036 | Silver Classic | Black & White | bw(02) + texture_contrast(Standard) + vignette(lens_darken_soft) |
| 037 | Selenium | Black & White | bw(01) + paper_toner(Selenium 1) |
| 038 | Infrared B&W | Black & White, Landscape | infrared(B&W IR Glow) |
| 039 | Night Walk | Creative | night(Blue) + film_grain(03) + blur_vignette(01) |

Built-ins are compiled in (`presets/builtin.rs`) from this table. Preset JSON (export/import format):
```json
{ "format": "colorazo-preset", "version": 1, "id": "u-1a2b", "name": "My Look",
  "categories": ["custom"], "include_local": true, "settings": { "stack": [ ... ] } }
```

### 8.2 Left panel (p.268, pp. 271–273; shared chapter pp. 45–74)
Through `azo-ui` (same as Silverazo): search field (presets **and** filters), Categories (built-in / personal,
show/hide, counts), Presets (thumbnails, hover preview, favourites, recently used), **Filters**, Last Edits (15),
History. Filters section specifics:
- The list shows the 63 filters alphabetically by their display name, each with a star (favourite) and a **chevron**.
  Selecting a category shows only the filters of that category (filter categories: Basic, Color, Contrast, Creative,
  Detail, Film, Light, Portrait, Tone; one filter may be in several).
- Clicking a filter name adds it with its default look. Clicking the chevron opens the look thumbnails of that filter
  (rendered from the current image, cached; p.271). Clicking a thumbnail adds the filter with that look.
- **Default look:** the first look is the default, marked with a filled bookmark on hover; clicking the hollow bookmark of
  another look makes it the default for that filter (stored in preferences, p.273).
- Looks can be favourites (gold star). The Favourites / Recently used buttons above the list filter it (p.273).
- Hover preview: hovering a filter name or a look thumbnail previews it as if added at the bottom of the stack.

### 8.3 Right panel looks menu (p.272)
The hamburger at the left of the blend menu lists all looks of that filter; hover previews, click applies the look's
values to this instance (keeping blend, mix, opacity and local adjustments).

### 8.4 History, Undo/Redo, Snapshots, Last Edits
Shared from `azo-ui` (Silverazo §8.3). History entries name the filter ("Color Grading: Balance", "Add Fog",
"Move Halation up").

---

## 9. GUI layout and behaviour (egui, through `azo-ui`)

Layout, menus, toolbar, compare modes, zoom, navigator, loupe, histogram, toasts, bottom bar, Preferences window and
keyboard shortcuts are those of Silverazo (Silverazo §9, §9.1, §9.2) with these differences:

- Reference image: Original only (no "Neutral B&W").
- Histogram default channel: RGB (not L). The zone-system row is hidden.
- Quick Export suffix `_CLZ`. Window title, About, icons: Colorazo.
- **Right panel (top → bottom):** Export as button · Loupe & Histogram (pin) · **Filters** stack · Save Preset button.
- **Filter section** (p.270, p.272, p.299):
  - Header row: drag handle `⠿` · on/off switch · filter name · reset arrow (Alt = keep local) · ✕ close. Click on the
    name collapses/expands.
  - Second row: looks menu (hamburger) · blend menu (hidden for the five filters of §5.2) · mix number `◐ 100`.
  - Filter controls (sliders, menus, the Color Grading wheel, the HSL tiles and range scale, pickers, "place centre"
    tools, an "Advanced" collapsible where the guide has one).
  - Separator · **Opacity** slider · **Add Local Adjustment** button · local adjustment list when the filter has any.
- **Reorder** (p.269): press and hold on the filter name (or the handle), drag up/down; a yellow line shows the drop
  position; release to drop. One history step.
- A **"+ Add filter"** button under the last section opens a searchable menu of all filters (as in Silverazo 0.2.1).
- Slider rules (p.329): defaults 0, 50 or 100 as specified; brightness-like sliders dark → bright; effect-strength
  sliders weak → strong; double-click resets; hover over menus previews.
- Pickers (White Balance, Remove Color Cast, Skin Smoothing, HSL): pipette button; while active the cursor is a dropper
  with a circle of the picker radius; Esc cancels; the sample uses the source image under the filter, i.e. the output of
  the filters above it.
- On-image tools: "place centre" (Center Light, Vignettes), light source and angle (Reflector), gradient line with
  handles for shift/rotation/transition (Two-Color filters, Graduated filters); drawn only while that section is
  selected.
- Hotkey default `Ctrl+Alt+C` (changeable in Preferences; the app reports a clash with another registered hotkey).

---

## 10. Files, standalone mode, non-destructive workflow (pp. 174–182)

Same as Silverazo §10 through `azo-io`, with:
- "Save and edit later" TIFF uses private tag **65001** for Colorazo settings (Silverazo keeps 65000). `azo-io` reads
  both and reports which app wrote it; opening a Silverazo edit in Colorazo offers "open the processed image".
- Config dir `directories::ProjectDirs("org", "colorazo", "Colorazo")`; i18n `assets/i18n/{en,es,de}.json` (UI spelling
  "Color", as Silverazo).

---

## 11. PhotoCraft integration (shared with Silverazo)

- All client and launcher logic lives in `azo-link` (phase 0). Colorazo passes
  `LinkApp { name: "Colorazo", exe: "colorazo", layer_file: "Colorazo.tif", hotkey: "Ctrl+Alt+C", tray_title: "Colorazo" }`.
- **One linked PhotoCraft for both apps.** Port, token file and exchange folder move from each app's config into a
  shared folder `<config dir>/azo-link/` (`link.json`, `pc.token`, `exchange/`). PhotoCraft allows only one
  `--automation-write-root`, so both apps must use the same exchange folder. Silverazo migrates its existing settings
  there in phase 0.
- `azo-link` connects per request (connect → auth → command → close) and holds a lock file in `azo-link/` while it
  talks to PhotoCraft, so the two apps never interleave commands.
- Phase 8 **probe** (record in `Silverazo/docs/photocraft-api-findings.md`): can a second client authenticate while
  another connection is open? Does a closed connection leave anything behind? If two connections at once are refused,
  the lock file is required (it is built either way).
- Launchers: `colorazo-launch` and `silverazo-launch` are the same program over `azo-link` with a different default app.
  If linked PhotoCraft already runs (port answers with the shared token), the launcher only starts its app in the tray.
  Otherwise it starts PhotoCraft linked and then **every installed azo app** it finds (known install folders) in the tray.
  So "Edit in PhotoCraft" from LightCraft can point at either launcher.
- Apply writes `<exchange>/Colorazo.tif` and drops it as a new layer "Colorazo" (findings: the file name becomes the
  layer name; one undo step). Cancel changes nothing.
- WASM plug-in `plugins/colorazo-filter`: same rules as Silverazo §11.4 (no imports, own allocator, band processing
  with canvas coordinates, blur radii capped so `3σ ≤ overlap`). Manifest `id "org.colorazo.color"`, name "Colorazo",
  params: `look` (choice: the built-in presets whose filters are all `plugin_safe`), `strength` 0..100 (100),
  `saturation` −100..100 (0), `warmth` −100..100 (0), `contrast` −100..100 (0). Not plug-in safe: `needs_stats` filters
  (Smart Contrast, Remove Color Cast Auto), Haze Removal, Detail Boost Large, Skin Smoothing, and anything with a blur
  above the overlap cap.

---

## 12. Phases, tasks and acceptance checks

**Phase 0 — Shared crates (in the Silverazo repository)**
- Create `azo-core`, `azo-io`, `azo-link`, `azo-ai`, `azo-ui` (§2.1) and move the code; Silverazo uses them by path.
  Add Oklab helpers, the 8 colour grain profiles and the border colour option to `azo-core` (Silverazo does not show
  them yet). Move the PhotoCraft link settings to the shared `azo-link/` folder and the AI models to `<data>/azo/models`,
  with a one-time migration of the user's existing files.
- Before moving anything, write a **golden test**: render all 64 Silverazo presets plus 5 local-adjustment cases on 3 test
  images and store hashes. After the split the hashes must be identical.
- ✅ Golden hashes identical; `scripts/check.ps1` passes; the Silverazo wasm plug-in still has an empty import section;
  GUI smoke test (open, edit, local point, AI mask, export, Ctrl+Alt+A round trip) unchanged; Silverazo released as
  0.3.0 (no new features) and the shared crates tagged `azo-v0.1.0`.

**Phase 1 — Colorazo workspace + engine skeleton**
- Repo `btx-007/Colorazo`, workspace, AGENTS.md (= §0), check scripts and CI copied from Silverazo and renamed.
- `space.rs`, `blend.rs` (14 modes), `stack.rs`, `registry.rs`, `stats.rs`, `cache.rs`, settings (de)serialisation and
  clamp; shared filters wired: Levels & Curves, Selective Tones, Haze Removal, Film Grain, Grain Profiles, Image Borders,
  Vignette; plus Global Adjustments, White Balance, HSL.
- `colorazo-cli apply --in a.tif --out b.tif [--preset "014 Teal & Orange"] [--settings s.json]`.
- ✅ Empty stack is bit-identical to the input (8- and 16-bit); every blend mode matches its formula on a 17×17 grid
  of (a, b) and Normal at mix 100 == filter result; encode/decode tables error < 1e-4; stack of 15 accepted, 16th
  refused; tiled == whole render for every wired filter.

**Phase 2 — Filters A: tone, contrast, detail**
- Black & White, Pure Contrast, Deep Contrast, Detail Boost, Texture Contrast, Smart Contrast, High Key, Low Key,
  Center Light, Solarization, Bleach Bypass.
- ✅ Per-filter tests of §6.0; Pure Contrast leaves Oklab hue and chroma unchanged (|Δ| < 1e-3); Smart Contrast gives the
  same result at proxy and full resolution (stats reuse); sign tests (High Key raises mean L, Low Key lowers it).

**Phase 3 — Filters B: colour**
- Color Grading, Colorize, Color Overlay, Color Contrast, Vibrance & Warmth, Two-Color Filter, Two-Color Custom,
  Graduated Color/Fog/ND/Custom, Light Balance, Skylight, Sunlight, Polarizer, Remove Color Cast, White Cleaner,
  Foliage, Autumn Warmth, Cross Processing, Duotone, Paper Toner, Paper & Ink, Style Toner, Infrared.
- ✅ Color Grading with all saturations 0 is identity, balance has no effect with Global only; Graduated ND keeps hue;
  White Balance on a picked grey patch makes it neutral (|a|, |b| < 0.005); Remove Color Cast reduces the mean cast of a
  tinted grey card by ≥ 90 %.

**Phase 4 — Filters C: light, softness, film**
- Soft Focus, Portrait Glow, Skin Smoothing, Halation, Fog, Pastel, Night Look, Muted Morning, Reflector, Blur Vignette,
  Lens Vignette, the four Film Looks (with the film tables), Old Photo, Instant Transfer.
- ✅ Halation with sensitivity 0 only touches pixels above the threshold; grain deterministic per seed and equal in
  tiles; every look of every filter renders without NaN; benchmark table of §5.1 recorded.

**Phase 5 — GUI**
- `colorazo-app` on `azo-ui`: right-panel filter sections (§9), drag reorder, blend menu with hover preview, mix and
  opacity, looks menu, "+ Add filter", Color Grading wheel (constraints, multi-select, HSL numbers), HSL tiles and range
  scale with chain button, pickers, on-image tools, stack cache in the render thread.
- ✅ Dragging a slider of the last of 8 filters updates the preview ≥ 15 fps on a 24 MP image; reorder by drag is one
  undo step; hover previews revert when the pointer leaves; double-click resets.

**Phase 6 — Presets, filters list, looks**
- 40 built-in presets with categories (count test), left-panel Filters section with chevrons, look thumbnails, default
  look bookmark, favourites, recently used, filter categories; Save Preset, import/export; Last Edits.
- ✅ Count test passes; export → import round trip gives identical Settings; changing a filter's default look changes
  what a click on its name adds, and survives a restart.

**Phase 7 — Local adjustments**
- Per-filter local adjustment lists through `azo-ui`; opacity field (§7.3); all tools including AI masks; Op slider on
  image and in the panel.
- ✅ A point with Op 100 on a filter at global opacity 0 shows the filter only under the point; a neutral point fully
  overlapping an Op-100 point halves it (normalisation); presets with `include_local` restore adjustments; deleting the
  filter deletes its adjustments.

**Phase 8 — Files, standalone, PhotoCraft link**
- Open/Save/Save As/Save All/Quick Export, drag & drop, Save and edit later (tag 65001), file-argument launch,
  single instance; `azo-link` with the shared link folder and lock; `colorazo-launch`; tray; `Ctrl+Alt+C`; the
  two-client probe.
- ✅ With Silverazo and Colorazo both in the tray and one linked PhotoCraft: Ctrl+Alt+A opens the image in Silverazo,
  Ctrl+Alt+C in Colorazo, each Apply adds its own layer, Cancel changes nothing; "edit later" TIFF reopens with original
  and settings; probe results written to the findings file.

**Phase 9 — WASM filter plug-in**
- No-import module, manifest, lite pipeline over the plug-in-safe presets, band/canvas coordinates.
- ✅ Import section empty (test); loads via `plugin.install`; output == `colorazo-cli` lite pipeline within 1/255 on an
  8-bit test image; tiled vs whole identical; count test of the plug-in look list.

**Phase 10 — Packaging and release**
- Per-user MSI like Silverazo (own UpgradeCode; `colorazo.exe`, `colorazo-launch.exe`, `colorazo-cli.exe`, plug-in
  `.wasm`, shortcuts, "Open with" entries), macOS `.app`, Linux tar.gz; version info via `winresource`; README with the
  privacy and code-signing sections; SignPath signing steps as in Silverazo `docs/code-signing.md`; user guide
  `docs/user-guide.html` opened from Help; release workflow copied from Silverazo (a missing macOS build does not block
  a release).
- ✅ Fresh install next to Silverazo → the linked shortcut starts PhotoCraft once with both apps in the tray → both round
  trips work; uninstalling one app leaves the other and the shared link folder working.

**[DEFERRED]** GPU pipeline (as Silverazo: only if the CPU proves slow); Affinity `.af` files (out of scope).

---

## 13. Manual features → plan coverage checklist

| Guide item (page) | Plan § |
|---|---|
| Opens unchanged, right panel shows only loupe + histogram (268) | 4, 9 |
| Filters appear in the order added; reorder by press-hold-drag with a yellow drop line (269) | 9 |
| Up to 15 filters, same filter several times, warning on the 16th (270, 330) | 4 |
| Section controls: switch, reset, close, blend menu, number, Opacity, Add Local Adjustment (270) | 4, 9 |
| Categories, All / Personal, filter looks via chevron, add with "+" (271–272) | 8.2 |
| Looks menu (hamburger) in the right panel with hover preview (272) | 8.3 |
| Default look = first; change it with the bookmark; favourites; recently used (273) | 8.2 |
| Every filter: blend modes (default Normal), global Opacity, local adjustments (273) | 5.2, 4, 7 |
| B/W Conversion with three modes (274) | 6.1 |
| Bi-Color Filters / User Defined (275) | 6.2, 6.3 |
| Bleach Bypass, Brilliance/Warmth (276) | 6.4, 6.5 |
| Classical Soft Focus (277, screenshot 270) | 6.6 |
| ClearView intensity (277–278) | 6.7 |
| Color Grading: global + 3 ranges, wheel, constrain, hue handle, sliders/HSL values, reset, balance, multi-select, default look, neutral look (279–286) | 6.8 |
| Color Stylizer, Colorize, Contrast Color Range, Contrast Only, Cross Balance, Cross Processing (286–289) | 6.9–6.14 |
| Dark Contrasts, Darken/Lighten Center, Detail Extractor, Duplex, Dynamic Skin Softener (289–291) | 6.15–6.19 |
| Film Efex Faded/Modern (film details)/Nostalgic/Vintage (292–293) | 6.20–6.23 |
| Film Grain; Film Grain (Branded): grain menu with hover preview, intensity, grain size (294–295) | 6.24, 6.25 |
| Fog, Foliage, Glamour Glow (296–297) | 6.26–6.28 |
| Global Adjustments: 10 sliders (298–300) | 6.29 |
| Graduated Filters / Fog / Neutral Density / User Defined (300–301) | 6.30–6.33 |
| Halation: intensity, spread, sensitivity, blur, glow, colorization + hue, default look (302–303) | 6.34 |
| HSL: 8 channels + global, hue/sat/lum/uniformity, vibrancy, picker radius, range scale, chain (304–310) | 6.35 |
| High Key, Image Borders, Indian Summer, Infrared Film, Ink, Levels & Curves, Low Key (310–314) | 6.36–6.42 |
| Midnight, Monday Morning, Old Photo, Paper Toner, Pastel, Photo Stylizer (315–317) | 6.43–6.48 |
| Polarization, Polaroid Transfer, Pro Contrast, Reflector Efex, Remove Color Cast (318–320) | 6.49–6.53 |
| Selective Tones: 4 sliders (321) | 6.54 |
| Skylight Filter, Solarization, Sunlight, Tonal Contrast (322–324) | 6.55–6.58 |
| Vignette Filter / Blur / Lens (324–326) | 6.59–6.61 |
| White Balance: pipette, radius 1–50, temperature −100..100 (327–328) | 6.62 |
| White Neutralizer (328) | 6.63 |
| Slider conventions, double-click reset, hover preview in menus (329) | 9 |
| Local adjustments on all filters; Op slider plus Size/Lm/Chr/Df (330) | 7 |
| Blending modes list and exclusions (130–133) | 5.2 |
| Shared interface: preferences, compare, zoom, loupe, histogram, snapshots, history, presets management, Quick Export (25–74) | 8, 9 (via azo-ui) |
| Local adjustment tools and management (74–128) | 7 (via azo-ui) |
| Standalone mode, Save/Save As/Save All, non-destructive edit later (174–182) | 10 |
| AI masks | 7.1 (shared, done in Silverazo phase 11) |
| GPU, Affinity files | 12 [DEFERRED] |
