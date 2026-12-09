Read docs/coda/BRIEF.md.

# PROV-PROOF-PER-FILE: the proof of a detection estimate names the file, not "the first file of the series"

**Goal.** The proof text recorded with an estimate of `features.detect` (floor, mass defect, minimum height) says what the value was measured on: that file.

**Why.** PROV-FILE-ESTIMATES records one `by_file` entry per file where the files disagree, but the proof string it carries is still "profile of the first file of the series" (`crates/mzlab-ops/src/run/feat/run_meta.rs`, `recipe_of`; the min height basis says "noise lump of the intensities of the first file of the series"). For a per-file detection that wording is wrong; for `features.align` and `features.gapfill` (series recipe) it is right.

**Read first.** `run_meta.rs` (`recipe_of`, `Meta`), `crates/mzlab-core/src/flow/run.rs` (`per_file_values`), `docs/agenti/rust-flow.md`.

**Done means.** 1. `features.detect` proofs name the file it was measured on (single-file bytes change too: allowed by the owner's rule of 9 Dec 2026, list them). 2. Same `prov/1` bytes on the site (.wasm), the app and the CLI, the wasm leg failing in CI. 3. Align and gapfill keep "first file". 4. Regenerate nothing by hand; itemise every test change.

**Out of scope.** The per-file recipe itself; `flow record`.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
