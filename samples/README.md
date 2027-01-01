# Sample renders

Made with `colorazo-cli apply --preset <n>` from Silverazo's `samples/photo/milestone.jpg`. Each file is named
after its preset number (`preset_<n>.jpg`); `colorazo-cli list` shows the names.

- `phase2/`: tone and contrast presets (004, 010, 021, 022, 027, 036).
- `phase3/`: colour presets (001, 005–009, 011, 014–019, 035, 037, 038).
- `phase4/`: light, softness and film presets (002, 003, 012, 013, 020, 023–026, 028–034, 039).
- `phase5/`: screenshots of the app (`COLORAZO_SCREENSHOT=<file> COLORAZO_PRESET=<n> COLORAZO_SELECT=<section>
  colorazo <image>`): preset 009 with the gradient tools, preset 014 with the Color Grading wheel.
- `phase6/`: the left panel: presets with thumbnails (preset 028 applied), and the Filters list with the
  Black & White look thumbnails (`COLORAZO_FOLD=categories,presets COLORAZO_LOOKS=bw`).
- `phase7/`: a local adjustment: Black & White on the whole photo, with a neutral control point (Op 0) keeping the
  blue cap in colour (`COLORAZO_PRESET="bw(01)" COLORAZO_SELECT=0 COLORAZO_LOCAL="0.63,0.15,22,0"`).
- `phase8/`: two images open at once: the strip at the bottom of the view and the bottom bar with Save all, Cancel
  and "Save and edit later" (`COLORAZO_PRESET=014 colorazo P1080858.JPG milestone.jpg`).
- `dodge_burn/`: filter 64 alone (`colorazo-cli apply --settings <file>` with one `dodge_burn` entry): looks
  Standard, Strong, Fine Detail and Large Areas; `crop_compare.jpg` shows original, Standard and Strong at 1:1.
- `auto_enhance/`: filter 66, look Standard (`compare.jpg`: original and result).
- `light_shaping/`: filter 65, look Standard (`compare.jpg`: original and result). The sample photo is a close-up,
  so the effect is mild; it is meant for landscapes.
- `phase9/`: what the PhotoCraft plug-in produces (`colorazo-cli apply --lite --preset <n>`): 014 Teal & Orange,
  030 Seventies, 039 Night Walk.
