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
  (1.5 %) need "the shared structure" with another blur radius. The shared `basic::structure` has a fixed 0.6 %.
  `filters::structure_at` uses the same formula with a free σ. It moves into `azo-core` in the next shared
  release, together with the B&W conversion.
- **Black & White (§6.1) is not built yet.** Its colour-filter conversion still lives in `silverazo-core`. It
  has to move to `azo-core` first, which is a Silverazo-side change made after the user has tested branch
  `phase0-azo-split`.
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

## Performance targets (BUILD_PLAN §5.1)

Not measured yet. Recorded here from phase 5 onward, once the app renders previews.
