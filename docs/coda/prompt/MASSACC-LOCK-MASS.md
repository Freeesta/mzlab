Read docs/coda/BRIEF.md.

# MASSACC-LOCK-MASS

**Goal.** The mass-accuracy report shows the lock mass the file's method declares.

**Why.** `lock_mass` (`crates/mzlab-feat/src/massacc/measure.rs`) looks for `metodo.calibrazione.lock_mass` in `index.run`/`index.source`; the method writers use `ms.calibration.lock_mass` and the index does not hold the method, so the field is always null (and the keys are Italian). Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/massacc/measure.rs`, `report.rs`, `crates/mzlab-core/src/method_raw.rs`, `crates/mzlab-lettori/src/waters/doc.rs`.

**Scope.**
- Read the lock mass from the method record of the file (Thermo and Waters) with English keys; null when absent.
- Test on a synthetic method record.

**Done means.** test passes; parity; no Italian left in the module. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
