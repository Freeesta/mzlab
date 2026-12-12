Read docs/coda/BRIEF.md.

# MASSACC-LOCK-INDEX: the declared lock mass reaches the report

**Goal.** The lock mass that the method declares must reach the mass-accuracy report. The old plan cannot be done as written: the index `run`/`source` objects hold no method, so `lock_mass` in `massacc/measure.rs` reads an absent path with non-English keys. Choose and state one way: keep `ms.calibration.lock_mass` of the `method/1` document in `run_json` of the index (format change, writer parity in `mzidx.py`, version bump), or read the method from the source at report time. Keys in English.

**Read first.** `crates/mzlab-feat/src/massacc/measure.rs`, the index writer and its area file under `docs/agenti/`.

**Done means.** A test on a synthetic method record shows the lock mass in the report; site, app and CLI agree byte for byte; `python3 tools/pre_pr.py` green.

**Out of scope.** Per-polarity models (row POLARITY-MIXED-MASSACC).

**Follow-ups.** Closing step of the brief.
