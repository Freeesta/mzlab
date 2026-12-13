# CI-PUSH-MERGE-GUARDS: parts

The full prompts of the rows merged into `CI-PUSH-MERGE-GUARDS` on 11 Dec 2026, unchanged. Archived after completion in [#4694](https://github.com/Freeesta/mzlab/pull/4694).

## CI-PUSH-WAIT

**Goal.** The pre-push hook warns when the PR's last run is still queued or running with no red job (up to 316 h of runner time in two days).

**Read first.** The pre-push hook, the stat-ci query.

**Done means.** The warning shows in that case only; measure with the same stat-ci query.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## CI-MERGE-MAIN-GUARD

**Goal.** `tools/fondi_main.py` refuses when the PR has no real conflict (up to 89 h of runner time in two days).

**Read first.** `tools/fondi_main.py`.

**Done means.** It refuses without a real conflict and still merges with one; test added; measure with the stat-ci query.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
