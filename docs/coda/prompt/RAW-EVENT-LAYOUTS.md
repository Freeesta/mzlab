Read docs/coda/BRIEF.md.

# RAW-EVENT-LAYOUTS: decode the scan-event layouts of Eclipse, LTQ Velos and LTQ XL

**Goal.** Decode the scan-event table of the three file families that RAW-UNKNOWN-EVENT-WARN reports, so MS2/MS3 levels, precursors and activation are read as msconvert reads them. Needs the public files of the study: the work runs where they are (the owner's Mac through Remote Control), or after they are copied to the private data repository. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `docs/agenti/raw-mzml.md`, `vendor/opentfraw/src/scan_event.rs`, `docs/agenti/readers-thermo-precursors.md`.

**Done means.** each family read whole and equal to msconvert on levels, precursors and counts; a synthetic fixture per layout in the repo (no real bytes); `crates/mzlab-core/tests/raw_equivalence.rs` hashes re-pinned. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
