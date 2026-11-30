Read docs/coda/BRIEF.md.

# PROV-FILE-ESTIMATES: `prov/1` records the estimated parameters of the first file only

**Goal.** A per-file step that estimates parameters from each file (`features.detect`: floor, mass defect, minimum height) records in `prov/1` the value every file really used, so the run can be reproduced and checked from the provenance alone.

**Why.** AUDIT-A, S1 (provenance), reproduced on `origin/main` fef1f149. `settle` (`crates/mzlab-core/src/flow/run.rs:243-262`) merges the outcomes of the items of a step: an estimate is taken only `if !act.estimates.iter().any(|e| e.0 == *name)` (`:254-255`), so the first item wins and its value is written into `act.params`, while `act.preset` is last-wins (`:246`). Measured with two synthetic unit-resolution files of mass defect 0.10 and 0.40: `prov.json` has `mass_defect` 0.0998 for the step (the label says "profile of the first file of the series", `crates/mzlab-ops/src/run/feat/run_meta.rs:57`), the recipe text inside the second file's `.mzfeatf` has `defect: 0.3998`, and nothing in `prov/1` says so. The per-file recipe is by design (`docs/agenti/flow-live.md:23`); the gap is the record. Second cause, by reading: `crates/mzlab-cli/src/flow_base.rs:112-114` captures the estimates before `lrscreen::adjusted` replaces floor and axis for a profile unit file, so even the first file's recorded floor can differ from the one used.

**Read first.** `crates/mzlab-core/src/flow/run.rs` (`settle`, `file_notes`, the `Activity` type), `crates/mzlab-cli/src/flow_base.rs:100-130`, `crates/mzlab-ops/src/run/feat/run_meta.rs`, `docs/agenti/flow-live.md`; `grep -n 'prov' docs/agenti/INDICE.md`.

**Done means.** 1. Reproduce first: a core test with a per-item runner that returns a different estimate per item, asserting the activity holds each item's value; a Flow test with the two synthetic files above asserting `prov/1` holds 0.10 and 0.40 with their file names. Both fail today. 2. `prov/1` keeps the step-level value only when all items agree; otherwise it holds one entry per file (name, value, proof) in input order, deterministic. If the schema needs a key, add it with the schema tool; existing keys keep their meaning and single-file runs keep their bytes. 3. The estimates are captured after every adjustment of the recipe (`lrscreen::adjusted` included): a test with a synthetic profile unit file asserts recorded floor = used floor. 4. `act.preset` follows the same rule as the estimates (no first/last mix). 5. The Flow card and `flow run --json` show the per-file values where they show the estimate today (interface text through `lang/` keys). 6. Parity site (.wasm) = app = CLI: the same `prov/1` bytes for the two-file run, the wasm leg failing, not skipping, in CI; module sizes before and after (`rotte` must not grow).

**Out of scope.** Changing the per-file recipe into one recipe for the series; other provenance fields (row STATES-PROV); `flow record`.

**Follow-ups.** Closing step of the brief.
