Read docs/coda/BRIEF.md.

# MCP-TYPED-FLAGS: typed flag schemas in the MCP `tools/list`

**Goal.** `mzlab-cli mcp` lists each tool with `flags: object`, so agents misplace flags (`ion_mz --adduct`). Give every tool an input schema with one typed property per flag (type, enum, required, repeat), derived from the catalog data that `commands --json` already has, never written by hand. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `docs/agenti/mcp.md`, `crates/mzlab-cli/src/cmd/mcp/tools.rs`, `docs/agenti/cli-catalog.md`.

**Done means.** an MCP test checks the schema of three tools (a flag with enum, a repeated flag, a required argument); `tools/list` stays under the size `mcp.md` promises. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
