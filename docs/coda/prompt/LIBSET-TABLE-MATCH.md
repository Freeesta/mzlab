Read docs/coda/BRIEF.md.

# LIBSET-TABLE-MATCH

**Goal.** `table.match` and `spectra.match` search several libraries at once with duplicate spectra grouped.

**Why.** `mzlab-lib/src/libset.rs` exists with tests only (`docs/agenti/spectral-match.md`); MassBank, MoNA and GNPS share spectra that now crowd the top hits. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `docs/agenti/spectral-match.md`, `crates/mzlab-lib/src/libset.rs`, `matchres.rs`, the match steps.

**Scope.**
- Library list parameter (default one library: same bytes); `group` of duplicates in the result.
- Parity site, app, CLI; check the `.wasm` cap rule.

**Done means.** tests pass; `commands --find "several libraries" --json` finds it. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
