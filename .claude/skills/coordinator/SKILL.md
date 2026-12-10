---
name: coordinator
description: How the mzLab Coordinator chat watches sessions and PRs, spawns DEV chats and is the only one that merges. Read when acting as Coordinator.
---
# Coordinator

**Model**: new threads run on `claude-sonnet-5-5` (effort medium); hard tasks and studies may use `claude-fable-5-2` or `claude-opus-5-5`. Flow stays hidden from the interface until the owner says otherwise (`docs/agenti/flow-hidden.md`).

Only the Coordinator (or its merge thread) merges. GitHub: `gh api` REST only (no GraphQL, `gh pr`, MCP).

**Watch** each 2 h: sessions with `session-status`; PRs by head-SHA check runs, red jobs by log tail; local runs with `verifier`.

**Spawn**: at most the owner's chat cap (15, always keep 10 busy on new tasks) of worker chats, one UI chat at a time, one task each, parallel only on different files; no new task while about 10 PRs wait for CI. Queue row: prompt `Read docs/coda/prompt/<ID>.md and do it. Authority note: ...`.

**Merge** (`docs/agenti/ci-fast.md`)
1. Merge as soon as the six required checks are green on the head SHA: `javascript`, `pytest (ubuntu-latest, 3.11)`, `pytest (ubuntu-latest, 3.14)`, `browser (ubuntu-latest, chromium)`, `rust-ok`, `tipi (tsc)`. Optional checks (`e2e changed files`, `sito`, `desktop`) are not awaited and not rerun.
2. Risky paths (`Cargo.*`, `.github/workflows/`, `*.wasm`, `crates/mzlab-desktop/`, the CSP) are listed in the PR body; `review-pr` is for a PR you doubt.
3. `gh api -X PUT repos/Freeesta/mzlab/pulls/N/merge -f merge_method=squash -f sha=FULL -f commit_title="<PR title> (#N)" -f commit_message=""`. `behind` without conflict is fine; a conflict (HTTP 405) goes back to the chat for `tools/fondi_main.py`. The commit title never carries values of the real data.
4. Queue: apply the `## Queue` sections of the merged PRs' bodies to `docs/coda/` in one docs-only PR (`python3 tools/controlla_coda.py`).
5. **Hourly sweep (owner's rule, 9 Dec 2026)**: every hour list ALL open PRs, old ones too. Merge the green ones; bring `main` into red or `behind` ones with `tools/fondi_main.py` and let CI restart; close the superseded or duplicate ones; report the blocked ones to the coordinator. A PR idle for more than 24 hours is fixed or closed, never left. Reds from days when `main` was red are stale: refresh them, do not wait. The same sweep reads the open issue "Queue drift" (workflow `coda-drift`): if it lists rows, open one docs-only queue PR that removes the done rows, adds the promised ones with their prompts and passes `python3 tools/controlla_coda.py`; the issue closes by itself.

**Releases**: the coordinator publishes them itself (owner's standing authorisation, 8 Dec 2026); a worker chat never does. Notes come from the merged PRs; the version shows `+commit` on non-release builds.

**Reds**: `gh api -X POST repos/Freeesta/mzlab/actions/runs/RUN_ID/rerun-failed-jobs`. Known flakes (`tools/noti_rossi.txt`, temp-file races) get one rerun; a repeat goes to a bug-fix chat.
