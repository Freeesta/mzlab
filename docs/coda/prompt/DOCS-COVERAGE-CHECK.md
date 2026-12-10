Read docs/coda/BRIEF.md.

# DOCS-COVERAGE-CHECK: Check that every tool of the toolbar and of Search is documented

**Goal.** The documentation stays complete: every entry of the toolbar and of the Search command list (`mzlab/web/barra.js` items, `cmd.*.name` keys of `mzlab/web/lang/en/commands.js`) is named on at least one page of `docs/manual/`, and every `mzlab-cli` family has a reference page.

**Read first.** `docs/agenti/manual.md`; `mzlab/web/barra.js` (items, `visible`, `feature`); `mzlab/web/lang/en/commands.js`; `tools/build_manual.py`.

**Choices.** A check in `tools/build_manual.py --check` (or a test in `tests/test_manual.py`) reads the visible names and looks for them in the pages. Entries that are hidden (Flow, QA/QC dormant, developer switches) are skipped through the same flags the interface uses, never by a hand-kept list. Missing entries: write the missing lines or pages in the same PR, then the check fails on new gaps.

**Done means.** (1) The check exists and passes. (2) The pages it made you add are listed in the PR body. (3) A test shows that a new `cmd.*.name` without a page fails.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Flow (mzFlow) pages while it is hidden; anything not named in the goal.
