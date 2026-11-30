Read docs/coda/BRIEF.md.

# MIN-POINTS-CYCLE: Propose min_points from the FWHM and the MS1 cycle time

**Goal.** `estimate` proposes `features.detect.min_points` (half the points of a peak, at least 3) from the median FWHM and the MS1 cycle time.

**Why.** The FWHM maps to `peak_width_s` since FWHM-DEAD-PARAMS, but `min_points` stays unproposed because `estimates/1` does not carry the cycle time (follow-up of #3709).

**Read first.** `docs/agenti/estimate.md`, `crates/mzlab-core/src/estimates.rs`, `crates/mzlab-core/src/estimates_targets.rs`, rule R-pts-1 in `crates/mzlab-llm/src/params_rules_det.rs` (`points`). Start with `grep -n 'estimate' docs/agenti/INDICE.md`, then `grep -n 'cycle' crates/mzlab-feat/src/params.rs`.

**Already on main (re-check before coding).** The estimate carries `fwhm` (minutes) and `dead`; `llm params` computes the cycle (`cycle_ms1_s`) from the file inspection, not from `estimates/1`.

**Done means.** 1. A `cycle` member (median spacing of the MS1 scans, minutes) in `estimates/1`, written by `features.estimate`, and a `cycle` measure in `estimate/1`. 2. A target `features.detect.min_points` made as in R-pts-1, with its `--set` line, rule and evidence; the instances of every algorithm may take it. 3. Schemas regenerated with their tool; tests on synthetic files; parity site=app=CLI (`estimate_set` is in `rotte`: do not grow it).

**Out of scope.** New step parameters; `adap_localmin` `search_rt` and `duration`.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
