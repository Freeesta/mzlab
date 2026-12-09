Read docs/coda/BRIEF.md.

# SEMIQUANT-ENGINE: standard-free concentration estimate in the engine

**Goal.** Implement the model chosen by SEMIQUANT-STUDY in Rust: ionisation efficiency from descriptors, response factor per row, concentration with its interval, calibrated on the user's standards when present. Output always carries the interval and the words `estimate` in its keys. One of the ten proposals of the external HRMS audit (A) of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`); owner's yes of 9 December 2026.

**Read first.** the merged study `SEMIQUANT_STUDY.md` (in `docs/studies/`, written by SEMIQUANT-STUDY) (created by SEMIQUANT-STUDY), `docs/agenti/calibration.md`.

**Done means.** step and CLI route, parity site, app, CLI; validation numbers on public data in the PR; `.wasm` growth inside the rule or a new lazy module. `python3 tools/pre_pr.py` green.

**Out of scope.** The interface (SEMIQUANT-REPORT).

**Follow-ups.** Closing step of the brief.
