Read docs/coda/BRIEF.md.

# APP-QUIT-JOBS-SITE

**Goal.** Site: the browser `beforeunload` prompt while a job (conversion, index build, feature or Flow run) runs, from one list of page job states shared with the app's quit question.

**Read first.** The app's quit question from PR 4581, the page job states.

**Done means.** One shared list of job states; the prompt shows only while a job runs; e2e test; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
