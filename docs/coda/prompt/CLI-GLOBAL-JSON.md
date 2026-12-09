Read docs/coda/BRIEF.md.

# CLI-GLOBAL-JSON: `--json` accepted before the subcommand

**Goal.** `mzlab-cli --json file info X` answers `unknown command --json`; agents often put global flags first. Accept `--json` (and only flags that every command shares) before the command name, same output as after it. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md`, `crates/mzlab-cli/src/entry.rs` (or the argument entry point that `grep -rn 'unknown command' crates/mzlab-cli/src` names).

**Done means.** a test pins both orders give the same bytes and exit code; the catalog guards (34,000 B compact `commands --json`, 20,500 B `flow steps --compact`) pass unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** New global flags.

**Follow-ups.** Closing step of the brief.
