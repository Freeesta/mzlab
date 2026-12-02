Read docs/coda/BRIEF.md.

# FLOW-CANCEL-KEEPS: a cancelled `flow run` keeps nothing (index saved at the end)

**Goal.** A cancelled `flow run` keeps the steps already finished, so the rerun reports them `cached`.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. `flow_cache.rs` `save` writes the index once at the end: after SIGINT, SIGTERM or SIGKILL nothing is kept (8 files, 1.8 GB: 12.6 s redone).

**Read first.** `docs/agenti/cli.md` flow section; `crates/mzlab-cli/src/flow_cache.rs`; the one-writer lock of PR #3892.

**Done means.** The index is saved after each step, whole (temp file then rename), under the run lock; a test kills a run after step one and the rerun reports it `cached` with identical bytes of a clean run; no temporary file is left. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
