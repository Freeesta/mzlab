Read docs/coda/BRIEF.md.

# EXAMPLE-VALIDATE: the public FullScan example passes `file validate`

**Goal.** `mzlab-cli file validate` calls the public example `FullScan-0min.mzML` INVALID: a chromatogram `TWC` with defaultArrayLength 5500 and an array of 120600 values, and unit UO:0000186 unknown to the validator table. Find which side is wrong (writer, validator or example) and fix that side; the site validator gives the same verdict. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `docs/agenti/raw-mzml.md`, the validator area file named by `docs/agenti/INDICE.md` (grep `validate`), `mzlab/web/esempi/` (list only, never read the big files whole).

**Done means.** the example (rebuilt with its tool if the writer was wrong) validates in CLI and site; a test pins it; changed bytes listed in the PR. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
