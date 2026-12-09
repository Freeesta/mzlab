Read docs/coda/BRIEF.md.

# RAW-QE-NCE: Q Exactive collision energy as set, filter kept

**Goal.** On every Q Exactive (base, Plus, HF, HF-X) mzLab writes the trailer eV as collision energy instead of the normalised energy set in the method, and rewrites the filter (`hcd15.61` instead of `hcd35.00`); `file method` then splits one precursor in several rows. Write the energy from the filter as msconvert does (keep the eV as its own term if useful), keep the filter text verbatim, group `file method` rows by the set energy. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `docs/agenti/raw-mzml.md`, `docs/agenti/method.md`, `vendor/opentfraw/src/scan_filter.rs`, `vendor/opentfraw/src/mzml.rs`.

**Done means.** synthetic Q Exactive fixture with trailer eV and filter NCE: mzML and `file method` as described; parity; changed fixtures and `raw_equivalence.rs` hashes listed. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
