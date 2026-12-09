Read docs/coda/BRIEF.md.

# POLARITY-MIXED-WARN

**Goal.** A file with both polarities never mixes them silently.

**Why.** With `polarity` 0 the detectors read the `1/all` section, where positive and negative scans interleave (ADAP runs reset, areas halve, positive adducts named on negative ions); `massacc` fits one model to the traces of both polarities. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-core/src/idxread.rs` (`section_of`), `crates/mzlab-feat/src/steps/detect.rs` (`polarity`), `untargeted/pipeline.rs`, `massacc/measure.rs`, `dia.rs`, `nature.rs`.

**Scope.**
- `features.detect` with polarity 0 on a file that has both polarities: error key naming the two counts (the user picks 1 or -1).
- `massacc`: one fit per polarity; DIA windows grouped per polarity.
- Synthetic switching mzML tests for each.

**Done means.** tests pass; parity site, app, CLI. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
