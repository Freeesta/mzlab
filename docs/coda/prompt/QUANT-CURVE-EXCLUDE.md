Read docs/coda/BRIEF.md.

# QUANT-CURVE-EXCLUDE: `quant.curve` honours exclusions of every row

**Goal.** Suspected on 7 December, never checked: `quant.curve` may ignore `exclude` for a QC or a sample that has no row in the instrument log. Reproduce with synthetic data; if real, apply the exclusion and log it like the others.

**Read first.** `docs/agenti/calibration.md`, `crates/mzlab-ops/src/run/table/curve.rs`, `crates/mzlab-ops/src/run/table/curve_read.rs`, `crates/mzlab-cli/src/flow_curve.rs`.

**Done means.** a test with an excluded QC and an excluded sample absent from the log: both excluded and logged; parity site, app, CLI; or the row closed with the evidence that it already works. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
