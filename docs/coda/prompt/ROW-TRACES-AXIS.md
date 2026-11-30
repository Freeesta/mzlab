Read docs/coda/BRIEF.md.

# ROW-TRACES-AXIS: the traces of a table row ignore the mass axis and the polarity of the table

**Goal.** `table row --traces` (and the same route of the app and the site) draws the XIC, MS1 and MS2 of a row in the m/z window of the table (Da on a unit-resolution table, ppm at high resolution) and in the polarity the table was detected in, with both written in the answer.

**Why.** AUDIT-A, S1, reproduced on `origin/main` fef1f149. In `crates/mzlab-feat/src/row.rs`: (a) `:382` `let tol = mz * ppm.abs() * 1e-6;` reads the tolerance as ppm only: the negative = Da convention of `axis::half` (`axis.rs:49-55`) is undone by `abs()`, and the default of the CLI is `--ppm 5` (`crates/mzlab-cli/src/table_row_cmd.rs:52`). On a unit-resolution table a 5 ppm window around m/z 107.098 is 0.0005 Da wide. Measured on two synthetic unit-resolution files: the XIC of a detected row has 1 and 0 non-zero points of 400 (maximum 512 counts); with `--ppm 2000` it has 75 and 76 points and an apex of 1.35e6. The page shows an empty chart for a real peak. (b) `section_pol` (`:253-257`) always takes the positive MS1 section when the file has one (`:408`), and the MS2 follows the polarity of file 0 (`:434`): on a polarity-switching file a negative table gets positive traces (by reading, not run). `Recipe::row_window` (`recipe.rs:122-128`) already gives the right window for the summaries of a row.

**Read first.** `crates/mzlab-feat/src/row.rs` (`row_traces` and helpers), `crates/mzlab-feat/src/recipe.rs` (`row_window`, `is_unit_text`), `crates/mzlab-feat/src/axis.rs`, `crates/mzlab-cli/src/table_row_cmd.rs`, `crates/mzlab-feat-table-wasm/src/lib.rs:422-450`; `grep -n 'row_traces' docs/agenti/INDICE.md docs/agenti/mappa.md`.

**Done means.** 1. Reproduce first: a test on a synthetic unit-resolution series asserting the XIC of a detected row holds its apex (within 20 % of the table height) with the default window; a second one on a synthetic polarity-switching file with a negative table asserting the traces come from the negative scans. Both fail today. 2. The tolerance goes through `axis::half`; with no `--ppm` the window is the one of the table (`row_window` from the recipe stored in the table), and an explicit `--ppm` still wins (negative = Da, documented in the help). 3. The polarity comes from the table, not from which section exists first; a table without a recorded polarity keeps today's order. 4. `row_traces/2` names the window (value and unit) and the polarity used; if that needs a new key, update the schema with its tool and bump only if the catalog rules ask for it. 5. High-resolution positive tables keep their bytes apart from the new keys. 6. Parity site (.wasm) = app = CLI on both tests, the wasm leg failing, not skipping, in CI; size of the `table` `.wasm` before and after (about 3 KB of room).

**Out of scope.** The phone viewer traces (row PHONE-TRACES), new charts, the row summaries.

**Follow-ups.** Closing step of the brief.
