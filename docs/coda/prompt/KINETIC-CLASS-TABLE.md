Read docs/coda/BRIEF.md.

# KINETIC-CLASS-TABLE: The class as columns of the feature table

**Goal.** `table.kinetic_class@1` writes the class and the numbers (Max/T0, Max/blank, treated/dark, tmax, t1/2) also as columns beside the rows of a `.mzfeat` (an opt-in output port; today only the `kinetic-class/1` report is written, so no existing bytes change). The table view can then sort and filter by class. No row is removed.

**Why.** mzflow study: `docs/studies/MZFLOW_SCREENS.md` §C (feature table with `class`, `max/T0`, `max/bl`, `t/dk` columns) and `docs/studies/MZFLOW_STUDY.md` §5 row 5.

**Read first.** `crates/mzlab-feat/src/flow_kinetic_class.rs`, `crates/mzlab-feat/src/store.rs` (extra columns of a `.mzfeat`), `docs/agenti/high-resolution-statistics.md`.

**Already on main (checked 28 Nov, re-check before coding).** The report with one class per feature and condition; the table format has no place for a text column of a condition, so first check how `features.union` carries its `origin` column.

**Done means.** 1. The port and the columns in Rust, one column set per condition, `na` never written as 0. 2. wasm + native + CLI byte test; `flow steps` catalog and agent docs. 3. The table view shows the class column.

**Out of scope.** Drawing the curves (FEATURE-KINETICS).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
