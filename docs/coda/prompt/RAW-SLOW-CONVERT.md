Read docs/coda/BRIEF.md.

# RAW-SLOW-CONVERT: find why one Q Exactive Plus file converts in 26 s

**Goal.** One Q Exactive Plus file converts in about 26 s instead of 0.7 s in 3 runs of 7. Profile it where the file is (owner's Mac, through Remote Control), find the cause, fix it or file the evidence. Found by the Orbitrap study of 8-9 December 2026 (23 public Thermo files compared with msconvert; owner's notes, files on the owner's Mac).

**Read first.** `docs/agenti/thermo-speed.md`, `docs/agenti/measurements-speed-raw.md`.

**Done means.** the cause named with numbers; if fixed, a row in `measurements-speed-raw.md` and a synthetic test that guards it. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
