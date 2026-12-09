Read docs/coda/BRIEF.md.

# FBMN-BUNDLE

**Goal.** One export step writes the GNPS feature-based molecular networking bundle.

**Why.** Quantification table + MGF + `ionnet/1` supplementary edges in the GNPS formats; listed as missing against MZmine in FLOW_GAPS. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `docs/studies/FLOW_GAPS.md`, `crates/mzlab-feat/src/flow_ms2.rs`, `docs/agenti/ion-groups.md`, the export steps.

**Scope.**
- Step `export.fbmn_bundle` (zip or folder), CLI route, parity test, format checked against the GNPS documentation.

**Done means.** tests pass; FLOW_GAPS row removed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
