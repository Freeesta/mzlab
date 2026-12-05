Read docs/coda/BRIEF.md.

# ESTIMATE-PRESET-CURRENT: The estimate shows what a named preset writes

**Goal.** In `estimate/1` (`params[]`), `current` today holds only what the plan writes for the instance itself; a value written only by its preset (`unit` `tol_da=0.5`, `orbitrap` `ppm=5`, `lr` `floor`) is null. Show the preset's value as `current` with its source, so the user sees the preset (user) beside the measure (auto).

**Why.** mzflow study decision "instrument presets": `features.estimate` may propose other values; the choice is logged as `auto` or `user`. INSTRUMENT-PRESETS added the presets and left `current` as it was.

**Read first.** `docs/agenti/estimate.md`, `crates/mzlab-core/src/estimates.rs` (`proposals`), `estimates_proposal.rs`, `crates/mzlab-core/src/flow/canon.rs` (`effective`).

**Already on main (re-check before coding).** Presets `unit` and `orbitrap` on `features.detect`, `features.align`, `features.gapfill`; `current` from the instance's own params.

**Done means.** 1. `current` (or a new key, chosen and stated) carries the preset's value and `current_from` `preset`/`plan`. 2. Same Rust in the CLI, the app op `lr_estimate` and the `rotte` `.wasm` `estimate_set` (`parity_estimate.rs`). 3. Docs and tests.

**Out of scope.** Applying an estimate.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
