Read docs/coda/BRIEF.md.

# PQN-NORM

**Goal.** PQN as a normalisation method of the feature table.

**Why.** `norm.rs` has none, sum, median and istd; PQN is the usual choice for samples of different dilution (urine, wastewater). Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `docs/studies/FLOW_GAPS.md`, `crates/mzlab-feat/src/norm.rs`, `docs/agenti/mzfeat-table.md`.

**Scope.**
- `Method::Pqn` (reference spectrum: median of the QC files, else of all samples), factors printed per file.
- Python reference check against a hand computation; parity site, app, CLI.

**Done means.** tests pass; `commands --find pqn --json` finds it; FLOW_GAPS row removed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
