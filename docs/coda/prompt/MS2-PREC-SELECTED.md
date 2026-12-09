Read docs/coda/BRIEF.md.

# MS2-PREC-SELECTED

**Goal.** The precursor of an MS2 scan is the selected ion (MS:1000744) when the file writes one; the window centre only as a fallback.

**Why.** `Scan::prec` (`crates/mzlab-core/src/idxread.rs`) returns the centre of the isolation window first. With an asymmetric window (offsets 0.4/1.4) or a refined monoisotopic selected ion (Orbitrap), the centre is up to 0.5 Da off, so `features.ms2_link`, spectrum routes and MS2 sums take the wrong precursor. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-core/src/idxread.rs` (`prec`), its callers (`grep -rn '\.prec(' crates`), `crates/mzlab-core/src/scantable/rows.rs` (how `iso` and `prec` are filled), `docs/agenti/mzfeat.md`.

**Scope.**
- Order: selected ion, else window centre, else `none`; neutral-loss scans keep their current reading (check `mzmlwrite.rs` notes).
- Synthetic mzML with an asymmetric window and one with selected ion != target: link, spectrum get and specsum pick the selected ion; parity site, app, CLI.
- List every golden or fixture whose bytes change in the PR body.

**Done means.** the synthetic cases pass; unit-resolution product-ion scans give the same bytes as before. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
