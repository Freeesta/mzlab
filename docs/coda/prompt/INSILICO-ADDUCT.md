Read docs/coda/BRIEF.md.

# INSILICO-ADDUCT

**Goal.** `spectra.insilico` uses the ion of the row when the feature table names one.

**Why.** `neutral` (`crates/mzlab-feat/src/flow_insilico.rs`) subtracts a proton; a sodiated or ammoniated precursor gets a candidate window 21-17 Da off. The help says so since the audit PR. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/flow_insilico.rs`, `steps/ident_spectra.rs`, `ionnet/` (the `ion` column), `docs/agenti/insilico.md`.

**Scope.**
- Optional `ion` per query from the table (`features.group` output) or a step parameter; default stays `[M+H]+`/`[M-H]-` (same bytes).
- `candidates/1` names the ion used; test with a `[M+Na]+` row.

**Done means.** test passes; parity site, app, CLI; default bytes unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
