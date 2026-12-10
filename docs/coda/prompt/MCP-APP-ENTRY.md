Read docs/coda/BRIEF.md.

# MCP-APP-ENTRY: the desktop app starts the MCP server

**Goal.** A user of the desktop app can point Claude Desktop at the app binary (`mzlab cli mcp --root FOLDER`) instead of installing `mzlab-cli` separately.

**Why.** `docs/agenti/mcp.md` documents the server for the CLI only; the app and the CLI share `mzlab_cli::execute`.

**Read first.** `docs/agenti/mcp.md`, `docs/agenti/llm-choices.md` (`mzlab cli` line), `crates/mzlab-desktop/src/main.rs`.

**Scope.** Check main: if `mzlab cli <arguments>` exists in the app binary, make `mzlab cli mcp ...` reach `mzlab_cli::cmd::mcp` with stdio kept clean (no window, no log on stdout); add the config snippet with the app path for each OS to `mcp.md`; one test that starts the binary and gets `tools/list`. If `mzlab cli` does not exist, say so in the PR and only remove this row.

**Done means.** The same tools list from the app binary as from `mzlab-cli --list-tools`; `python3 tools/pre_pr.py` green.

**Out of scope.** HTTP transport, signing.

**Follow-ups.** Closing step of the brief.
