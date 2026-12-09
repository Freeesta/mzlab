Read docs/coda/BRIEF.md.

# FILE-RESPONSE-EVIDENCE: Per-file response factor as evidence

**Goal.** When one file of a time series has a lower instrument response, the background ions that should stay constant drop with it and many rows look like `decreasing`. Report, as evidence only, the response of each file against the series, measured on the persistent background ions.

**Read first.** `docs/agenti/tic-background.md` (`ticbg.rs`), `docs/agenti/high-resolution-statistics.md`, `crates/mzlab-feat/src/flow_kinetic_class_cells.rs`, `crates/mzlab-core/src/statcmp.rs`.

**Done means.** (1) One Rust function: per file, the median ratio of its persistent background ions (or of the rows classed `background`, state which and why) to the series median, with the count of ions used and their spread. (2) `table.compare` and `table.kinetic_class` print it in `choices` and add a warning key when a file is outside a printed threshold (a `--set` parameter). (3) Nothing is normalised: areas, classes and existing bytes of the rows stay; the factor is a new member. (4) Parity site, app, CLI on a synthetic series with one file scaled by a known factor (invented values).

**Out of scope.** Applying the factor (a follow-up with an opt-in parameter).

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
