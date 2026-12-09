Read docs/coda/BRIEF.md.

# NORM-ISTD-WINDOWS: one internal standard per RT window

**Goal.** Follow-up of NORM-MULTI-ISTD (PR 4289): let the user name one standard per RT window (`istd_windows`) besides the nearest-RT rule, logged per row.

**Read first.** the merged PR of NORM-MULTI-ISTD, `docs/agenti/mzfeat-table.md`.

**Done means.** synthetic test with two windows; parity site, app, CLI; default bytes unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
