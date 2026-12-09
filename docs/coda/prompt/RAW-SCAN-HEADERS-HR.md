Read docs/coda/BRIEF.md.

# RAW-SCAN-HEADERS-HR: complete per-scan headers in the Thermo mzML

**Goal.** The mzML of high-resolution `.raw` lacks mass resolving power (MS:1000800), lowest/highest observed m/z, preset scan configuration and ion injection time on LTQ FT/Orbitrap XL; `fileContent` names only MS1; PDA spectra are not written. Add what the file holds, as msconvert does (CLAUDE.md: every mzML the best it can be). Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `vendor/opentfraw/src/mzml.rs`, `crates/mzlab-core/src/rawreader/header.rs`, `docs/agenti/raw-mzml.md`.

**Done means.** synthetic fixture shows each term; mzML validates; parity site, app, CLI; `raw_equivalence.rs` hashes re-pinned; PDA may be a follow-up row if large. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
