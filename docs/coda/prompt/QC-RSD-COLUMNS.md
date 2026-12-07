Read docs/coda/BRIEF.md.

# QC-RSD-COLUMNS: QC RSD of every row as export columns

**Goal.** An opt-in set of columns in the feature table exports and in the table view: RSD (%) over the `qc` files of area, height and normalised area, with the number of QC files that count.

**Why.** The QC CV exists only as the filter rule `qc_cv_max` (`filters.rs`, `filters_blank.rs`); the user cannot read it per row. mzmine 4.11 shows QC RSD columns.

**Read first.** `docs/agenti/mzfeat-table.md` (filters, `qc_cv_max`), `crates/mzlab-feat/src/qc.rs`, `crates/mzlab-feat/src/filters.rs`, `crates/mzlab-feat/src/export.rs`, `crates/mzlab-feat/src/view_table.rs`.

**Scope.**
- One function for the per-row value, shared with the filter (same divisor `cv_ddof`, same cells of `norm::measured`), so the column and the filter never disagree.
- Columns `qc_rsd_area`, `qc_rsd_height`, `qc_rsd_norm` (only with a normalisation), `qc_n`; empty with fewer than 2 QC files. Off by default: existing exports keep their bytes.
- Switch in the export step parameters (`--set`), in the CLI export and in the table view column chooser.
- Parity test site, app, CLI on a synthetic table with 3 QC files.

**Done means.** Values equal to the filter's CV on the same row; opt-in off gives the old bytes; `commands --find "qc rsd" --json` finds it. `python3 tools/pre_pr.py` green.

**Out of scope.** Changing the filter defaults.

**Follow-ups.** Closing step of the brief.
