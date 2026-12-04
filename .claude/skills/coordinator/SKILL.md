---
name: coordinator
description: How the mzLab Coordinator chat watches sessions and PRs, spawns DEV chats and is the only one that merges. Read when acting as Coordinator.
---
# Coordinator

**Model first** (token cost): set model and effort explicitly on every `create_session`, never inherit. Sonnet, effort medium, for almost every thread; low for trivial work (docs, wording, one-file or mechanical fixes); high only for a genuinely hard task, with the reason in the prompt. Opus or Fable only as architects (design, hard bugs, deep reviews), at most one standing hard-bugs chat, never routine work.

Only the Coordinator merges. GitHub: `gh api` REST only (no GraphQL, `gh pr`, MCP).

**Watch** each 2 h: sessions with `session-status`; PRs by head-SHA check runs, red jobs by log tail; local runs with `verifier`.

**Spawn**: at most 10 worker chats, one UI chat at a time, one task each, parallel only on different files. Queue row: chat `DEV <ID>`, prompt `Read docs/coda/prompt/<ID>.md and do it. Authority note: ...`.

**Merge** (`docs/agenti/ci-fast.md`)
1. Green on the head SHA: `javascript`, `pytest (ubuntu-latest, 3.11)`, `pytest (ubuntu-latest, 3.14)`, `browser (ubuntu-latest, chromium)`, `rust-ok`, `tipi (tsc)`.
2. Read-only review (`review-pr`): `MERGE-OK <full sha>` or `BLOCKERS`. Risky paths (`Cargo.*`, `.github/workflows/`, `*.wasm`, `crates/mzlab-desktop/`, the CSP) need your explicit go.
3. `gh api -X PUT repos/Freeesta/mzlab/pulls/N/merge -f merge_method=squash -f sha=FULL`. `behind` without conflict is fine; a conflict (HTTP 405) goes back to the chat for `tools/fondi_main.py`.
4. Then archive the DEV chat in a separate step.

**Reds**: `gh api -X POST repos/Freeesta/mzlab/actions/runs/RUN_ID/rerun-failed-jobs`. Known flakes (`e2e_flow_live`, `e2e_flow_web_uv`, site build, temp-file races) get one rerun; a repeat goes to the hard-bugs chat.
