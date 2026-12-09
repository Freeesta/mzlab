Read docs/coda/BRIEF.md.

# RAW-FAIMS-FILTER: no FAIMS where there is none, filter text whole

**Goal.** mzLab writes FAIMS CV=0 on Fusion and Exploris files without FAIMS, loses `cv=` in the filter of a PRM with FAIMS, and drops `w`, `sid=`, `lock` and `@ptr` from filters. Write FAIMS only when the scan has it and keep every filter token. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `vendor/opentfraw/src/scan_filter.rs`, `vendor/opentfraw/src/mzml.rs`, `docs/agenti/raw-mzml.md`.

**Done means.** synthetic filters with each token round-trip byte for byte; no FAIMS term without FAIMS; parity; changed fixtures listed. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
