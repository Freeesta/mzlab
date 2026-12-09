Read docs/coda/BRIEF.md.

# HAZARD-EXECUTOR

**Goal.** `annot.hazard` runs in the Flow in site and app.

**Why.** Listed in `HOLES` and `SOLO_APP` as descriptor only; FLOW_GAPS names it the next step with PQN. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `docs/studies/FLOW_GAPS.md`, `crates/mzlab-feat/src/steps/ident_annot.rs`, `docs/agenti/ecosar.md`.

**Scope.**
- Executor in `attributio-all`, CLI route, parity test, removal from `HOLES`/`SOLO_APP`.

**Done means.** tests pass; FLOW_GAPS row removed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
