Read docs/coda/BRIEF.md.

# MCP-SUMMARY-CAP: `--share summary` answers within the promised size

**Goal.** With `--share summary` the `flow_steps` tool returns about 43 KB while `docs/agenti/mcp.md` promises under 32 KB (the first rows are about 4 KB each). Cap summary answers by bytes, say how many items were left out and how to get them. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `docs/agenti/mcp.md`, `crates/mzlab-cli/src/cmd/mcp/share.rs`.

**Done means.** a test runs every tool with `--share summary` on the synthetic fixtures and asserts each answer is under the cap with a `truncated` note when cut. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
