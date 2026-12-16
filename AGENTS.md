# AGENTS.md — rules for coding agents in this repo

Project: **Colorazo**, a Rust colour-effects filter editor (stack of up to 15 filters), sister app of Silverazo,
linked to PhotoCraft. The full specification is `BUILD_PLAN.md`. Read sections 0–1 and the current phase first.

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
12. Clean-room naming: never use the names "Nik", "DxO", "Color Efex", "Viveza", "Silver Efex", "U Point", "ClearView",
    "Film Efex", "Polaroid" or real film brand names in the UI, file names or assets. Filters use the Colorazo names of
    the table in BUILD_PLAN §6.0. Comments may cite a guide page.
