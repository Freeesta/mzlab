Read docs/coda/BRIEF.md.

# NORM-UNSCALED-CELLS: a file with no normalisation factor is read and written as zero

**Goal.** A file that cannot be scaled (factor NaN) is never taken as area 0: the exports mark its cells as not available in one way, and the blank rule and the blank subtraction leave it out and name it.

**Why.** AUDIT-A, S1, reproduced on `origin/main` fef1f149. `norm::factors` (`crates/mzlab-feat/src/norm.rs:151-159`) gives NaN to a file whose statistic is 0 or not finite: the usual case is internal-standard normalisation with a solvent blank that has no standard peak. Then: (a) `sig8` (`export.rs:62-67`) writes every non-finite number as `0`, so `csv_full` (`:121-126`) writes the cell as area 0 with its height and state DETECTED, `quant` (`:155`) and `csv_semicolon` write 0, while xlsx writes an empty cell and mzTab `NaN` (`export_mztab.rs:186-193`); (b) with `quantity: norm_area` the blank rule reads the unscaled blank as `None` (`filters_blank.rs:87-90`) and `blank_level` turns it into 0 (`:111`), so the row passes as if the blank were clean; (c) `blank_subtract.rs:39-41` `(a * f - cut).max(0.0)` turns NaN into 0. Measured: two samples and one blank without the standard, factors 1.5, 0.75, NaN, a contaminant of area 6e5 in the blank and ten times less in the samples: `csv_full` writes the blank cell `0,100000,DETECTED`, `quant` writes 0, and the blank rule with `norm_area` keeps the row that `quantity: area` drops.

**Read first.** `crates/mzlab-feat/src/norm.rs`, `export.rs`, `export_mztab.rs`, `filters_blank.rs`, `blank_subtract.rs`, `view.rs` (`blank_evidence`, the `fallback_all` list); `grep -n 'normal' docs/agenti/INDICE.md`.

**Done means.** 1. Reproduce first: tests for (a), (b) and (c) on the three-file table above; they fail today. 2. Exports: the cell of an unscaled file is written the same way in `csv_full`, `quant` and `csv_semicolon` as in xlsx (empty), never as 0; mzTab keeps `NaN`. Tables where every factor is finite keep their bytes (goldens unchanged). 3. Blank rule and subtraction: an unscaled blank file is left out of the level and named in `counts.blank` (a list like `fallback_all`, capped the same way); an unscaled sample cell is not available, not 0. If no scaled blank is left, the existing no-level path applies and the evidence says why. 4. The view counts and the step log name every file without a factor (the user decides: the choice is visible). 5. Parity site (.wasm) = app = CLI on the three-file table, the wasm leg failing, not skipping, in CI; module sizes before and after in the PR body.

**Out of scope.** How the factors are computed; the `NA` text of row NA-CELL-STATE and the states of MZTAB-CELL-STATE (do not change their defaults); speed of the exports (row EXPORT-SHEET-MEMORY).

**Follow-ups.** Closing step of the brief. Say in the PR body which bytes changed and for which input.
