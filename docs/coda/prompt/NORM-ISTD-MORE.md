Read docs/coda/BRIEF.md.

# NORM-ISTD-MORE: internal standards: per RT window and the CLI proposal

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/NORM-ISTD-MORE.md`; read it first.

1. **NORM-ISTD-WINDOWS**: Follow-up of NORM-MULTI-ISTD (PR 4289): let the user name one standard per RT window (`istd_windows`) besides the nearest-RT rule, logged per row.
2. **NORM-ISTD-CLI**: Follow-up of NORM-MULTI-ISTD: a CLI command that returns the read-only internal standard proposal (`istd_propose`) with `--json`. Needs about 150 B of catalog room: trim elsewhere first, never raise the guards, never shorten summaries.

**Read first.** `docs/coda/parti/NORM-ISTD-MORE.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: NORM-ISTD-MORE`.
