# Tuning notes

Decisions where the code differs from, or fills a gap in, `BUILD_PLAN.md`. Add a line whenever a constant is
tuned (AGENTS.md rule 7).

## Phase 1

- **Global Adjustments, contrast pivot.** The shared contrast curve turns around a pivot. Silverazo uses the
  image's mean L, which is a whole-image measurement. Colorazo uses a fixed pivot of 0.5 on Oklab L. That way the
  filter needs no statistics, stays plug-in safe and gives the same result in every tile (`filters/global.rs`).
- **Global Adjustments, red / green / blue.** The channel gain `1 + 0.25·t` is applied in linear light, and each
  pixel's linear luminance is put back afterwards (the same as `warm`).
- **White Balance.** The gains `Y(c)/c` are limited to 0.25..4. The luminance is kept per pixel.
- **Haze Removal.** `needs_stats` stays false (the filter works without statistics, as the plug-in needs).
  The app still measures the atmospheric light once on the proxy, through `measure`, and reuses it at full
  size and in tiles, as Silverazo does.
- **Levels & Curves.** Levels and the master curve act on each encoded channel, followed by that channel's own
  curve (§6.41 "RGB applies the master curve to all three channels"). They do not act on Oklab L.
- **Vignette.** It uses the shared tone curve on the encoded luminance, and scales the pixel in linear light (as
  Silverazo's RGB path). Pixels the curve does not change keep their exact value.
- **Film Grain / Grain Profiles, chroma grain.** Independent noise fields are added to Oklab a and b, with
  amplitude `0.3 · color/100 · a_L` (Film Grain) or `0.3 · a_L` (colour profiles). Hardness and clumping
  act on L only.
- **HSL.** Channel weights use the HSV hue (the UI's colour wheel), while the hue shift is applied to the
  Oklab hue. Uniformity pulls toward the centre of the channel's *current* range, not its factory centre.
- **Local adjustments.** The opacity masks are computed on the **source** image (in linear light), not on each
  filter's input. A selection therefore does not move when a filter above it changes the colours, and the
  source is converted only once per render. A local adjustment's own `opacity` field (the mask strength in
  Silverazo) stays at 100; Colorazo's Op slider is `LocalValues::opacity`.

## Phase 2

- **Structure with a free radius.** Pure Contrast (Dynamic, 3 %), Deep Contrast (0.6 % and 3 %) and Bleach Bypass
  (1.5 %) use `azo_core::filters::basic::structure_at`. It is the shared structure formula with a free blur
  radius, added to `azo-core` for Colorazo; Silverazo's golden hashes are unchanged.
- **Black & White.** It uses the shared B&W conversion `azo_core::filters::bw`, which was moved there from
  `silverazo-core`. Sensitivities stay 0, since the guide's filter has only a colour filter. Brightness and
  contrast act on the grey value, with the contrast pivot at 0.5.
- **Contrast pivot.** Every contrast slider in phase 2 (Detail Boost, High Key, Low Key, Pure Contrast
  Standard) uses the shared curve around 0.5, as Global Adjustments does.
- **Bleach Bypass, look 04 Cool.** "As 01, then `warm(−0.3)`" needs a stored value. So the filter has a
  `warmth` parameter (−100..100, 0) that the UI may hide; look 04 sets −30.
- **Solarization.** The 0.05 transition is a smoothstep from `th − 0.025` to `th + 0.025`. B&W mode solarises the
  luma and blends toward the grey result.
- **Smart Contrast.** The percentiles are taken with `select_nth` on the proxy's L. Levels are applied only when
  `p99.5 − p0.5 > 0.01`. Without stored measurements (the plug-in), the filter measures the image it gets.
- **Center Light.** `r` comes from the shared vignette shape: a full-strength darkening vignette maps L = 1 to
  1 − r. Centre, size and shape therefore behave exactly like the vignette's.

## Phase 3

- **Fog was built early.** Graduated Fog is "the Fog result of §6.26 mixed by G", so Fog (a phase 4 filter) came
  with it. Graduated Fog uses Fog's default brightness (85) and no tint.
- **Gradient sliders.** `blend`, `shift` and `rotation` live in one shared `GradientParams` struct, flattened into
  each filter's JSON keys (`grad_nd{shift: 20}` works). `G` is measured on the whole canvas, so tiles agree.
- **Graduated Custom strength.** Each colour's strength sets both its saturation (`0.8·t`, the Two-Color Custom
  scale) and how much of it is applied. At 0 the colour does nothing.
- **Colorize, Multiply.** "Brightened by 1/Y(c)·0.5" is read as multiplying by the colour scaled to luma 1
  (`p·c/Y(c)`), so the tint does not darken the image.
- **Foliage, leaf colours.** Above 50 turns leaves toward yellow-green (a lower HSV hue), below 50 toward
  blue-green. Golden moves the HSV hue toward 70° by at most `30°·w`.
- **Autumn Warmth** moves the HSV hue (the foliage mask is defined on HSV).
- **Paper Toner** converts with the linear luminance (encoded), then uses the shared toning engine with the
  shared toning table (17 tonings; "Neutral" is not a look).
- **Style Toner** uses the film model's split tint: soft light with `hue_rgb(h, 1)`, weighted by `amount·wS/wH`
  of Oklab L.
- **Polarizer.** The sky mask is multiplied by the colour weight `smooth(0.05, 0.2, s)` (the §6.0 rule), so grey
  clouds are not darkened. The per-pixel contrast uses the shared contrast curve.
- **Remove Color Cast** is marked plug-in safe; the plug-in will offer Picked mode only. Auto measures on the
  proxy, with its own measurement as a fallback.
- **Infrared:** the glow (`screen(ir, blur)·tg`) is read as `lerp(ir, screen(ir, blur(ir, 1.5 %)), tg)` and acts
  in every method.
- **Infrared tuning** (separate commit). On a real photo the exact formula made mottled leaves into white patches:
  the foliage term switches on and off between neighbouring pixels, and the hard clamp cuts everything above white.
  Now the foliage mask is blurred (σ 0.4 %), and values above 0.75 roll off softly toward 1
  (`0.75 + 0.25·(1 − e^(−(x − 0.75)/0.25))`). Foliage is still bright and sky still dark.

## Phase 4

- **Night Look, Reflector.** The looks list the default first (Blue; Soft Gold), so look 01 matches what a new filter
  gets. Night hues: Blue 220°, Green 140°, Violet 275°, Amber 40°; Neutral = no tint.
- **Reflector.** `d` = distance from the source along the light direction (units of the short side); behind the
  source, the plain distance. Angle 0 points right, 90 down. Colours (linear): Gold (1, .85, .55), Soft Gold
  (1, .92, .75), Silver (.95, .97, 1).
- **Blur Vignette.** The area comes from the shared vignette shape; the transition is `r^(0.25 + 1.5·tt)`. The blur
  is `(0.5 + 4.5·strength) %` in linear light.
- **Lens Vignette.** `ρ` = superellipse distance from the centre, 1 at the corners (shape 0 = circle);
  `k = 2.0 − 1.4·size`; `out = p·(1 + amount·(1 − cos⁴(atan(ρk)))·1.5)` in linear light.
- **Halation** returns the pixel unchanged where the halo is exactly 0, so with sensitivity 0 only pixels above the
  threshold (and their halo) change. The film halo colour without colorization is (1, .35, .2).
- **Skin Smoothing.** The skin weight is a Gaussian on the Oklab (a, b) distance, `σ = 0.015 + 0.06·reach`, times
  the colour weight `smooth(0.02, 0.05, C)`. The three detail bands are 0.15 %, 0.6 % and 2 % blurs.
- **Muted Morning** tints Green 110°, Brown 30°, Violet 280° by soft light at 30 %; Neutral = no tint. Its grain
  is the film grain layer at half the slider.
- **Old Photo.** Sepia / Silver / Salt Print use the shared tonings `sepia1`, `platinum`, `antique` on the
  luminance. Early / Faded / Yellowed Color use the film model with Early 1, Faded 1 and Early 3 Warm Print, with
  that film's own fade, grain and vignette left out (the filter has its own sliders).
- **Instant Transfer.** Border = shared Image Borders type 7, size 25, in the type's own colour. Mottling = smooth
  value noise with cells of 3 % of the short side, ±0.05·texture on Oklab L. Split tint: cyan 190° in the shadows,
  warm 40° in the highlights, at `0.3·color shift`.
- **No blend menu** (`blend_allowed: false`): Blur Vignette, Lens Vignette, Instant Transfer.
- **Portrait Glow** follows the formula exactly. With the default softness it adds a soft glow without making the
  image brighter on average (soft light pulls it back).

## Performance targets (BUILD_PLAN §5.1)

Measured with `cargo run --release -p colorazo-cli --example bench` on the development laptop (6 cores / 12
threads, 2.0 GHz base; the plan assumes an 8-core PC), with Silverazo's `milestone.jpg`. The stack is Color
Grading 01, Detail Boost 01, Vibrance & Warmth 01, Texture Contrast Standard and Vignette.

| Target | Plan | Phase 4 | After the speed-up |
|---|---|---|---|
| Proxy, long side 1600 px, 5 filters | ≤ 80 ms | 214 ms | 149 ms ✗ |
| One change in the last filter, with the cache | ≤ 30 ms | 38 ms | 21 ms ✓ |
| Full 24 MP (6000×4000), 5 filters | ≤ 4 s | 2.2 s | 1.6 s ✓ |

What was changed:
- **Memory allocator.** The CLI (and the app, phase 5) uses mimalloc. The default Windows heap maps fresh pages for
  every new full-size image: a plain copy of a 1600×1200 image took 9 ms with it and 1.2 ms with mimalloc. This
  was most of the gain.
- The final clamp after the stack and `split_oklab` now run on all threads (no measurable gain, kept because it
  is harmless).

What was ruled out:
- **The cube root in Oklab.** A Halley-iteration cube root, deterministic and within 2.4e-7, made the Oklab
  conversion only 18 % faster (17 → 14 ns a pixel). It is not worth a change to azo-core, so azo-core is unchanged.

Where the rest goes: each filter now takes 18–32 ms on the proxy, and that is arithmetic, not memory. Each sRGB
encode or decode (table lookup) costs about 5 ns, and a filter makes 6–10 of them per pixel, on top of its own
work. Reaching 80 ms on this laptop would need about half the arithmetic in every filter, for example by
converting to linear light or Oklab once per stack instead of once per filter. That changes the render design.
It is left open for now. Phase 5 can keep the preview responsive by rendering a smaller proxy while a slider
is being dragged.

## Phase 5 (app)

- **Drag preview size.** While a slider is dragged the app renders an 800 px proxy (Silverazo uses 640 px), then
  the 1600 px proxy once the pointer has been still for 250 ms. Measured on this laptop: 6 ms per frame at 800 px
  and 19 ms at 1600 px for the 8-filter drag check, so both sizes would meet the 15 fps target.
- **Gradient handles.** The line follows `filters::shapes::Gradient` exactly (a test checks that the engine's
  gradient is ½ on the drawn line). Handles: centre = Vertical Shift, light blue = Rotation, grey = Blend (the
  edge of the soft band, `T/2` from the line).
- **HSL pipette.** It selects the channel whose centre hue is nearest to the HSV hue of the picked colour.
- **Color Grading wheel.** Hue goes counter-clockwise from red at the right; saturation grows outward. With several
  ranges selected, a drag moves all of them by the same amount (main range = the last one clicked).
- **Picker radius.** The radius is set in screen points and converted to image pixels at the current zoom.
- The hue range editor is copied from Silverazo's colour-range editor. Moving it into `azo-ui` is a later change in
  the Silverazo repo.

## Phase 6 (presets, filters list)

- **Filter categories.** §8.2 names nine categories but does not assign the filters. The assignment is in
  `presets/filter_categories.rs`; every filter has at least one category, and every category has at least three
  filters (tested).
- **Presets without local adjustments.** In Colorazo, local adjustments belong to a filter. A preset saved
  without "Include local adjustments" therefore applies its filters with none. Silverazo instead keeps the
  image's current adjustments, which Colorazo can't do because they hang on filters the preset may not have.
- **Last Edits.** Saving and exporting arrive in phase 8. Until then, Last Edits records the stack of an image
  when another image is opened and when the app closes (only if the stack is not empty).
- **Look thumbnails** show the current stack with that look added at the bottom, like the hover preview. They
  are rendered at 240 px with their own stack cache, so the looks of one filter share the work of the stack
  above.
- **Look names.** The Filters list shows looks as "01 Neutral", numbered as in the looks menu (§8.3).
- **Screenshot mode** gained `COLORAZO_FOLD=<sections>` and `COLORAZO_LOOKS=<filter id>` for documentation
  screenshots. It never writes the user's library or preferences.

## Phase 7 (local adjustments)

- **Master switch.** §7.1 asks for Silverazo's master checkbox. A Colorazo filter has no such field in the plan, so
  `FilterInstance::locals_enabled` was added (JSON `locals_enabled`, default true). Off, the filter ignores its
  adjustments but keeps them.
- **Focused filter.** The plan says that selecting a filter's adjustment shows only that filter's dots. The app
  goes one step further: the selected filter section always decides which dots are drawn and which list Delete,
  Ctrl+C / Ctrl+V and M act on. Selecting another section drops the selected adjustment and the armed tool.
- **Mask overlay.** "Color" tints the mask of the hovered or selected adjustment, as in Silverazo. "B&W" shows the
  filter's whole opacity field (§7.3) instead of Silverazo's combined mask, because that field is what decides
  where the filter applies.
- **On-image sliders.** These are Size (points) and Op. The arrow adds Lm, Chr and Df / Fe. Silverazo's Brightness,
  Contrast and Structure rows don't exist here.
- **AI input.** The AI models get the 1600 px preview proxy (it is larger than their 1024 px input) instead of the
  full image. Colorazo's working space is already sRGB-encoded, so no conversion from linear light is needed.
- **Screenshot mode** gained `COLORAZO_LOCAL=x,y,size,op;…`: control points on the selected filter.

## Dodge & Burn (filter 64)

Shared maths; its constants are recorded in Silverazo's `docs/tuning.md` ("Dodge & Burn"). Colorazo runs it on
Oklab `L` (`filters::on_l`). For the plug-in's blur cap it counts as one blur reaching 2.5 σ (`reach_pct`).

## Light Shaping (filter 65)

Shared maths; its constants are in Silverazo's `docs/tuning.md` ("Light Shaping"). Runs on Oklab `L`. The tile
margin cap went from 25 % to 100 % of the short side for it (`render::tile_margin`).

## Auto Enhance (filter 66)

Not in the plan (user's idea, 2027-01-01). Measured on a copy with a long side of 512 px; the rules are in
`Recipe::from`. Tuned by eye on 30 of the user's photos, then tried on 50 others (not committed), plus 6 flat
developments of RAW files. What the photos changed:

- Darkest areas went black: black point starts at `L` 0.13 and is only half applied, contrast is weaker below the
  middle, shadows are always opened a little.
- Foggy forests and nights lost their mood: brightening and shadow opening fade out with a dark middle tone (`day`);
  a pale, colourless veil counts as fog and is only partly cleared.
- Neon grass, electric skies and yellow lamps: less extra colour for greens, blues, skin and very bright pixels.
- Grey skies turned violet: at most 35 % of a colour cast is removed, warm casts even less.
- Speckled flat skies: the faintest details (below about 0.01 `L`) are not strengthened.
- Two CC0 portraits (not committed), one pale, one darker. The darker one was fine at once. On the pale face pores,
  spots and noise stood out and the eye area turned yellow: fine texture of skin-coloured areas is no longer
  strengthened (edges are), and pale yellowish colours get less extra colour. The price: autumn leaves and dry grass
  gain a little less colour.
- Hence the **Photo Type** menu (`Recipe::for_type`): Landscape drops the care for skin and adds detail, haze removal
  and sky (×1.25, ×1.25, 0.8); Portrait halves contrast and detail, nearly leaves sky and haze alone and guards
  coarser skin texture too. General lies between them.

## Phase 9 (WASM filter plug-in)

- **Lite pipeline** (`colorazo-core/src/lite.rs`). It is shared by the plug-in and `colorazo-cli apply --lite`.
  - It runs the chosen preset's stack. Saturation / Warmth / Contrast add one Global Adjustments filter at the end.
  - Strength is the opacity of the result over the original, exact at 0 and 100.
  - Input is the stored (sRGB-encoded) values, which is already Colorazo's working space, so no conversion is
    needed.
- **Plug-in safe presets: 35 of 40.** Left out:
  - 001 Clean Pop: Smart Contrast measures the whole image.
  - 005 True Color: Remove Color Cast measures the whole image.
  - 008 Clear Air: Haze Removal.
  - 023 Soft Portrait and 025 Studio Clean: Skin Smoothing.

  Detail Boost with the Large radius is refused too (no preset uses it).
  - `FilterInfo::plugin_safe` stays as it was. The lite module adds the plan's extra exclusions
    (`lite::kind_is_safe`, `instance_is_safe`).
- **Blur cap.** All blurs together must reach at most `overlap − 2` = 62 px.
  - `reach_pct` is read as 2σ per blur. Halation and Soft Focus count as 3 chained blurs, Infrared and Deep
    Contrast as 2.
  - One common cap on σ is found by bisection, as in Silverazo.
  - On big photos, wide blurs (glows, fog, blur vignette) are therefore smaller than in the desktop app.
    `colorazo-cli --lite` applies the same cap.
- **Tile border 64 px**, as Silverazo. Tiles match the whole-image render exactly:
  - host test: all 35 looks;
  - wasm test: four looks with chained blurs, blend modes, grain and vignettes, 0/255 difference.
- **Speed work**, measured in instructions per pixel in wasmi, the interpreter PhotoCraft uses
  (`profile_cost`, an ignored test; built with the test-only `profile` feature).
  - Measured costs of single operations: `powf` 716 instructions, `cosf` 491, `atan2f` 283, `cbrtf` 82, the
    sRGB tables ~55, an Oklab round trip ~800.
  - Exact rewrites:
    - lens vignette: `cos⁴(atan x) = 1/(1+x²)²`, and the column and row powers computed once each;
    - `enc` above 1 (colours past white, before `fit`) as `∛v·(∛v)^¼` instead of `powf`, kept out of line.
  - Near-exact rewrites (relative error < 3e-6, also in the desktop app):
    - fixed powers through `PowP` (azo-core's `PowFixed`): film gamma, cross-process curves, High/Low Key,
      Deep Contrast, blur vignette, lens vignette root;
    - cos/sin from azo-core's quarter-degree tables: hue rotation, Color Contrast, `ab_of`.
  - Result: mean of the 35 looks 6,439 → ~5,800. The film looks with grain went from 12,800 to ~10,000–12,000
    (039 Night Walk is the slowest).
  - Grain is most of what remains: three blurred noise fields, in shared azo-core code. Making it cheaper would
    change Silverazo's grain too, so it is left alone.
- **Expected time in PhotoCraft.** Silverazo measured ~4,200 instructions per pixel → ~30 s for 26 MP on 12 cores.
  At that rate:
  - most Colorazo looks take 20–45 s on 26 MP;
  - the grainy film looks take ~80 s, which is over PhotoCraft's 60 s limit. They work on photos up to about
    18 MP. The desktop editor has no limit.
  - The speed guard in `wasm_module.rs` is 14,000 per tile pixel.


## Plug-in: Dodge & Burn slider, no Light Shaping (2026-12-18)

- The PhotoCraft plug-in has a **Dodge & Burn** slider (0–100, default 0 = off). It sets burn = dodge = the slider;
  size and threshold stay at their defaults. Its two blurs (σ, then σ/4) count in the tile-border blur cap, so on
  very large photos the spots it looks at are a little smaller than in the editor, as for the other wide blurs.
- Cost in the wasm plug-in (512 × 256 test picture): neutral 191 → 3,053 instructions per pixel; on the most expensive look (039 Night Walk) 12,283 → 15,121. The slider adds the filter after the preset, before the Saturation / Warmth / Contrast filter.
  On the slowest looks this moves the 60-second limit from about 18 to about 15 megapixels.
- **Light Shaping is left out of the plug-in.** Its reach is 9 × its size (45 % of the short side at the default),
  far beyond PhotoCraft's tile border (at most 256 px, 64 px used); capped to fit, it would be a different,
  much smaller effect.
