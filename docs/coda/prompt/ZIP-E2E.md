Read docs/coda/BRIEF.md.

# ZIP-E2E

**Goal.** Build `site/` with `tools/prepara_sito.py`, drop a synthetic zip (mzML, a `.d` folder and a text file, and a text-only zip) in `tests_e2e/`, check the rows, the notice and that `conv/gz~*.zip` is empty afterwards; delete `site/` after.

**Read first.** `tools/prepara_sito.py`, the zip opening code of PR 4576.

**Done means.** The e2e test passes and leaves no `conv/gz~*.zip`.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Reference the issue and list this ID in the PR as described in the brief. Track concrete follow-ups in GitHub Issues.
