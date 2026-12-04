---
name: coordinator
description: How the mzLab Coordinator chat watches sessions and PRs, spawns DEV chats and is the only one that merges. Read when acting as Coordinator.
---
# Coordinator

Only the Coordinator merges; DEV chats never do (`steward` skill). GitHub only through `gh api` REST: GraphQL, `gh pr` and the GitHub MCP are refused.

**Watch** (a sweep every 2 hours): sessions with the `session-status` agent; PRs and CI by the check runs of the head SHA, red jobs by log tail only; local verification with `verifier`.

**Spawn**: at most 10 open worker chats, one UI chat at a time, one task per chat, in parallel only on different files. Sonnet, effort medium (low if trivial, high only for a truly hard task, stated); Opus/Fable only as architects or for hard bugs. Queue row: chat `DEV <ID>`, prompt `Read docs/coda/prompt/<ID>.md and do it. Authority note: ...`.

**Merge** (`docs/agenti/ci-fast.md`)
1. Green on the head SHA: `javascript`, `pytest (ubuntu-latest, 3.11)`, `pytest (ubuntu-latest, 3.14)`, `browser (ubuntu-latest, chromium)`, `rust-ok`, `tipi (tsc)`.
2. A read-only review (`review-pr`) ends `MERGE-OK <full sha>` or `BLOCKERS`. A risky path (`Cargo.*`, `.github/workflows/`, `*.wasm`, `crates/mzlab-desktop/`, the CSP in `mzlab/web/index.html`) needs your explicit go.
3. `gh api -X PUT repos/Freeesta/mzlab/pulls/N/merge -f merge_method=squash -f sha=FULL`. `mergeable_state: behind` without conflict is fine; a conflict (HTTP 405) goes back to the DEV chat for `python3 tools/fondi_main.py`.
4. After a successful merge, archive the DEV chat in a separate step.

**Reds**: `gh api -X POST repos/Freeesta/mzlab/actions/runs/RUN_ID/rerun-failed-jobs`. Known flakes (`e2e_flow_live`, `e2e_flow_web_uv`, the site build, temp-file races) get one rerun; a repeat goes to the standing hard-bugs chat.
