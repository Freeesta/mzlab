Read docs/coda/BRIEF.md.

# CI-PAGES-GATE-WAIT: the deploy gate of pages.yml stops polling

**Goal.** The `gate` job of `pages.yml` polls the required checks of the pushed commit (`tools/ci_cancello.py`) for 25 min on average: 28 runner-hours in two days (stat-ci, 5-6 Dec 2026), a runner doing nothing. Keep the same rule (the site is published only when test, rust and sito-rust are green on that commit of main, never an older site over a newer one) without an idle runner.

**Why.** CI-SOBER (owner, 6 Dec 2026): least total runner time.

**Read first.** `pages.yml` (`gate`, `deploy`), `tools/ci_cancello.py` and `tests/test_ci_cancello.py`, `docs/agenti/ci-fast.md`.

**Idea to measure.** A deploy started by `workflow_run` (completed) of the three workflows on main, which checks the other two by the API and deploys the artifact of the pages run of the same commit; or the gate started late (after the build). Check the security of `workflow_run` (no code of a pull request runs with write rights).

**Done means.** Runner-minutes of `pages` before/after per push in the PR body; same publish rule, tested; no check of a pull request changed.

**Out of scope.** The build of the site, the lab copy (`tools/lab/qqq-pages.yml`).

**Follow-ups.** Closing step of the brief.
