Read docs/coda/BRIEF.md.

# ISO-FIT-TABLE: the isotope batch over a feature table

**Goal.** `iso-fit` already takes a batch (`formula` with `;`, `spectra` list; `iso-fit-batch/1`, `crates/mzlab-core/src/isofit_batch.rs`). Feed it the apex scans of the rows of a feature table: for each row (or the rows chosen) take the MS1 scan at the apex of the feature in each file, as `spectrum get FILE --scan N` reads it, name it `row id · file`, and compare it with the formula of the row (annotation) or a list given. CLI: `ion fit TABLE.mzfeat --set formula=...` or a `table` route, `--json`, a check of the rows found; same rows from the page (a window opened from the feature table with the batch table and its CSV/Excel download, through the `isofit` module) and from the app. Measure the time on a synthetic table of 500 rows x 6 files (`tools/dati_sintetici.py`), one fit is about 0.2 ms in a debug build.

**Read first.** `docs/agenti/isotope-fit.md`, the area file of the feature table (`grep -n feature docs/agenti/INDICE.md`).

**Done means.** One row per feature, file and formula with score, sticks found and M shift; site = app = CLI byte for byte (parity test); an e2e step opens the window and downloads the table.

**Out of scope.** The score itself and the single comparison.

**Follow-ups.** Closing step of the brief.
