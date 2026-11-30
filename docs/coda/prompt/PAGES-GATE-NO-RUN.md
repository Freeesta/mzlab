Read docs/coda/BRIEF.md.

# PAGES-GATE-NO-RUN: the deploy gate closed on a green commit

**Goal.** The deploy gate never closes with "no push run" while the run exists, and a re-run of an old gate cannot publish an older site over a newer one.

**Why.** Audit C, CI, on origin/main `fef1f149`:
- `tools/ci_cancello.py:24-25,77-79`: after `MISSING_POLLS = 10` polls of 60 s in which a required workflow is not in the listing, the gate fails with `no push run on this commit`.
- It happened on a green commit. `pages.yml` run 46397411012 (commit `2bad043d`), gate log at 2026-11-30T10:19:35Z: `gate closed, the site is not deployed: fail: no push run on this commit: test.yml`. The API lists `test.yml` push run 46397410896 on that commit, created at 10:10:03Z, conclusion success. The gate fails closed, so nothing wrong was published, but the green commit was not deployed until the next push. The cause is not known: the gate logs nothing of what each poll found.
- `tools/ci_cancello.py:36` asks `actions/runs?head_sha=<sha>&event=push&per_page=100` once, with no second page and no per-workflow query.
- By reading only, to confirm: `.github/workflows/pages.yml:501` advises "a re-run of this job after a re-run of the red check opens it", and the `deploy` job (lines 516-540) does not check that its commit is still the head of `main`: re-running the gate of an older run after a newer deploy would publish the older site.

**Read first.** `tools/ci_cancello.py` (whole, about 100 lines); `tests/test_ci_cancello.py`; `.github/workflows/pages.yml` lines 480-535; `docs/agenti/ci-fast.md` (the deploy gate lines: `grep -n 'ci_cancello\|gate' docs/agenti/ci-fast.md`).

**Done means.**
- Every poll logs, per required workflow, what it found (run id, status, conclusion, or "not listed" with the count of runs returned).
- A workflow missing from the listing is asked directly (`actions/workflows/<file>/runs?head_sha=<sha>&event=push`) before it counts as missing; the listing is paged. "Missing" closes the gate only when the direct query is empty for `MISSING_POLLS` polls in a row, and the message then says so.
- The `deploy` job stops with a clear message when its commit is not the head of `main` any more (one `git ls-remote origin refs/heads/main` comparison), unless the reading above proves the case cannot happen: then state why in the PR body and fix the advice text instead.
- New cases in `tests/test_ci_cancello.py` with the injected `runs` / `jobs` / `sleep` functions the module already takes: a run that the listing omits but the direct query returns (gate opens; fails on `fef1f149`), a run that appears after 15 polls, a workflow truly absent (gate closes with the new message).
- The gate still fails closed on every doubt: no path opens it without a green conclusion of each required check.
- `docs/agenti/ci-fast.md` updated; `python3 tools/pre_pr.py` green.

**Out of scope.** Which checks are required; the caches (`CI-CACHE-PR-SAVES`, in row `AUDIT-C-LOW`); `release.yml`.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
