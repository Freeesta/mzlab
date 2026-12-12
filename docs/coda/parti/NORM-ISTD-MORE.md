# NORM-ISTD-MORE: parts

The full prompts of the rows merged into `NORM-ISTD-MORE` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/NORM-ISTD-MORE.md`.

## NORM-ISTD-WINDOWS: one internal standard per RT window

**Goal.** Follow-up of NORM-MULTI-ISTD (PR 4289): let the user name one standard per RT window (`istd_windows`) besides the nearest-RT rule, logged per row.

**Read first.** the merged PR of NORM-MULTI-ISTD, `docs/agenti/mzfeat-table.md`.

**Done means.** synthetic test with two windows; parity site, app, CLI; default bytes unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## NORM-ISTD-CLI: `table istd` command for the standard proposal

**Goal.** Follow-up of NORM-MULTI-ISTD: a CLI command that returns the read-only internal standard proposal (`istd_propose`) with `--json`. Needs about 150 B of catalog room: trim elsewhere first, never raise the guards, never shorten summaries.

**Read first.** the merged PR of NORM-MULTI-ISTD, `docs/agenti/cli-catalog.md`, `docs/agenti/cli-agenti.md`.

**Done means.** command, schema, exit codes pinned, parity with the site route, catalog guards unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
