Read docs/coda/BRIEF.md.

# FT-LOBE-SCOPE

**Goal.** Side-lobe marking only where a Fourier transform made the spectrum, and every dropped row counted in the output.

**Why.** `fourier_artefacts` (`crates/mzlab-feat/src/post.rs`) marks any feature 20-200 ppm from a 50 times taller one at the same apex, on every high-resolution file, time-of-flight included; `align` drops them (`drop_artefacts` on). A resolved 15N or 34S peak, or a trace co-eluter, can go. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/post.rs`, `align.rs` (`drop_artefacts`), `crates/mzlab-core/src/scantable.rs` (analyzer code), `docs/agenti/mzfeat.md`.

**Scope.**
- Mark only when the file's analyzer is FTMS; never mark a row at an isotope fine-structure step (15N, 33S, 34S, 18O) of the tall row.
- The align log names how many rows were dropped as lobes, per file.
- Synthetic tests: TOF file keeps the weak co-eluter; Orbitrap fine-structure 15N row stays; a real lobe pattern is still marked.

**Done means.** tests pass; parity site, app, CLI; changed fixtures listed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
