Read docs/coda/BRIEF.md.

# RAW-PRECURSOR-REF: MS2 spectrumRef names the real parent scan

**Goal.** mzLab takes the last MS1 seen as the precursor's `spectrumRef` (`rawreader/extra.rs`, `parents`); msconvert uses the trailer «Master Scan Number» (Fusion, Exploris 240), which can be another scan. Use the trailer value when present and valid, else the current rule. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `crates/mzlab-core/src/rawreader/extra.rs`, `crates/mzlab-core/src/rawfilter.rs`, `docs/agenti/readers-thermo-precursors.md`.

**Done means.** synthetic file whose master scan is not the last MS1: the reference follows the trailer; files without it unchanged; parity. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
