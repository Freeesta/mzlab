Read docs/coda/BRIEF.md.

# ISO-PATTERN-SPAN

**Goal.** Theoretical isotope patterns of polyhalogenated formulas are whole; Sn and Se patterns are checked.

**Why.** `fine_pattern` (`crates/mzlab-core/src/isoscore.rs`) cuts at `MAX_SHIFT + 0.5` (run: a Br6 formula ends at M+6, M+8..M+12 missing). Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-core/src/isoscore.rs`, `mzlab/chem/isoscore.py` (reference), `tools/generate_isotopes.py`, `tests/test_isoscore.py`.

**Scope.**
- Cut at `MAX_SHIFT + 2 x (Cl + Br + S)` (or the span where the pattern falls under `min_rel`), engine and reference alike.
- Sn and Se are already in `isotable.rs` on main: add the organotin test only (other missing elements: ISOTOPES-ALL-NATURAL).
- Tests: Br6 pattern to M+12, an invented organotin with 120Sn as base peak.

**Done means.** tests pass; Python parity green; scores of formulas without halogens unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
