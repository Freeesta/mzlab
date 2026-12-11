Read docs/coda/BRIEF.md.

# CI-PUSH-MERGE-GUARDS: two guards that save runner hours

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/CI-PUSH-MERGE-GUARDS.md`; read it first.

1. **CI-PUSH-WAIT**: The pre-push hook warns when the PR's last run is still queued or running with no red job (up to 316 h of runner time in two days).
2. **CI-MERGE-MAIN-GUARD**: `tools/fondi_main.py` refuses when the PR has no real conflict (up to 89 h of runner time in two days).

**Read first.** `docs/coda/parti/CI-PUSH-MERGE-GUARDS.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: CI-PUSH-MERGE-GUARDS`.
