Read docs/coda/BRIEF.md.

# MCP-SERVER: `mzlab-cli mcp`, a stdio MCP server over the CLI (AU-11)

**Goal.** Desktop assistants (Claude Desktop, Cowork, other MCP clients) drive mzLab through MCP without a shell, with the propose, review, execute flow of `docs/studies/AGENT_USE_STUDY_2.md` §7 (option B).

**Why.** Owner's go given on 7 Dec 2026 (record it in `llm-choices.md`, replacing the proposal line). mzmine 4.11 ships an MCP assistant; agent use of mzLab is a project priority. Today agents need a shell (`docs/agenti/for-agents.md`).

**Read first.** `docs/studies/AGENT_USE_STUDY_2.md` §7, `docs/agenti/llm-choices.md` (proposal line), `docs/agenti/llm-subagents.md` (reason held against it), `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md`, `crates/mzlab-cli/src/exit.rs`.

**Scope.**
- `mzlab-cli mcp --root FOLDER [--share none|summary|tables]` (default `summary`): JSON-RPC 2.0 over stdio, MCP `initialize`, `tools/list`, `tools/call`. Each tool runs a CLI command in-process (`mzlab_cli::execute`): same JSON, same exit code (as a tool error with the `err.*` key).
- Tools generated from `commands/1` (commands marked agent-usable), never hand-written; plus `plan_propose`, `plan_review` (returns `flowdry/1` and `review_id` = SHA-256 of plan and inputs), `plan_execute(review_id)` (refused with `err.mcp.review.stale` when an input changed), `read_output`.
- `--share` fixed at start only; no tool changes it, deletes files, writes outside `--root` or opens the network. Raw spectra, mzML and vendor files are never returned. Strings from file names and CSV cells are escaped, capped and marked as data.
- Every call and payload (SHA-256, size) is appended to `--root/mcp-log.jsonl` in `llmlog/1` form.
- `mzlab-cli mcp --list-tools --json` prints the generated catalog. A short setup page for Claude Desktop (config snippet) in `docs/agenti/for-agents.md`.
- Parity: technical limit, stated in the PR body: a stdio server cannot run in a browser page; the site keeps the built-in assistant. The desktop app exposes the same server only if `mzlab cli` exists there (separate row).

**Done means.** Tests: `--list-tools` equals the agent-usable commands (a new command appears with no server edit); stale `review_id` runs nothing; `--share none` returns no table row; `../` refused as usage error; the same plan through MCP and `flow run` gives the same `prov.json` bytes; catalog guards untouched or lowered. `python3 tools/pre_pr.py` green. Split into two PRs if it passes 500 lines per file.

**Out of scope.** HTTP transport, remote servers, any network tool.

**Follow-ups.** Closing step of the brief.
