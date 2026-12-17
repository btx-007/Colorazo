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

## Performance targets (BUILD_PLAN §5.1)

Not measured yet. Recorded here from phase 5 onward, once the app renders previews.
