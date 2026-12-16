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
