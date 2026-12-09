Read docs/coda/BRIEF.md.

# AGILENT-EMPTY-WRITE: Agilent scans without peaks written as empty spectra

**Goal.** Agilent scans without peaks are now counted in the warnings (PR 4272) but still left out of the mzML; msconvert writes them as empty spectra. Write them too, so spectrum counts and indexes match msconvert (owner's rule: aligning saved results needs no extra decision).

**Read first.** `docs/agenti/agilent.md`, `docs/agenti/reader-coverage.md`, the merged PR 4272.

**Done means.** synthetic fixture with empty scans: same spectrum count as msconvert; parity; changed fixtures and coverage rows listed. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
