# CLAUDE.md: handoff for Claude Code

@AGENTS.md

## What this project is
**Colorazo** is a colour-effects editor written in Rust. Up to 15 filters are stacked, each with its own blend mode,
mix, opacity and local adjustments. It is the sister app of Silverazo (`../Silverazo`) and links to PhotoCraft in
the same way. **`BUILD_PLAN.md`** is the source of truth: read sections 0–1 and the current phase (§12) first.

## Layout
- The shared crates (`azo-core`, `azo-io`, `azo-link`, `azo-ai`, `azo-ui`) live in the Silverazo repo. For now they
  are used through path dependencies to `../Silverazo/crates/*`. Once Silverazo tags `azo-v0.1.0`, `Cargo.toml`
  switches to that git tag (§2.2), and CI stops cloning Silverazo.
- `crates/colorazo-core`:
  - `space.rs`: the working space E = sRGB-encoded RGB.
  - `blend.rs`
  - `stack.rs`: Settings and JSON.
  - `registry.rs`: one line per filter.
  - `settings/<id>.rs`: Params, ranges and defaults.
  - `filters/<id>.rs`: INFO, looks, `apply`, tests.
  - `render.rs`: stack, opacity field, tiles, proxy.
  - `stats.rs`, `cache.rs`
  - `presets/builtin.rs`: the 40 recipes of §8.1.
- `crates/colorazo-cli`: the headless `apply` and `list` commands.

## Where the work stands
`docs/HISTORY.md` has the timeline. `docs/tuning.md` lists every place where the code interprets or deviates
from the plan.

## Working with the user
- The user is not a Rust developer. Explain results in plain language, and show images rather than code when
  asking for feedback.
- Ask before anything that is hard to undo (installing into PhotoCraft's plug-in folder, changing PhotoCraft
  settings, pushing, tagging or releasing).
- The user may hand phases to OpenCode + DeepSeek. Keep the code modular, tested and commented.
