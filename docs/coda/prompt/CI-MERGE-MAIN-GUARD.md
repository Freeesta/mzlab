Read docs/coda/BRIEF.md.

# CI-MERGE-MAIN-GUARD

**Goal.** `tools/fondi_main.py` refuses when the PR has no real conflict (up to 89 h of runner time in two days).

**Read first.** `tools/fondi_main.py`.

**Done means.** It refuses without a real conflict and still merges with one; test added; measure with the stat-ci query.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
