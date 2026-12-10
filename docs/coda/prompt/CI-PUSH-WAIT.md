Read docs/coda/BRIEF.md.

# CI-PUSH-WAIT

**Goal.** The pre-push hook warns when the PR's last run is still queued or running with no red job (up to 316 h of runner time in two days).

**Read first.** The pre-push hook, the stat-ci query.

**Done means.** The warning shows in that case only; measure with the same stat-ci query.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
