Read docs/coda/BRIEF.md.

# CLI-SCHEMA-KEYS: every JSON answer names its schema the same way

**Goal.** `raw masscal` names its schema `format` instead of `schema`, and `ion formula --json` has no `schema` key. Add the `schema` key (keep `format` too, so no agent breaks), and add a contract test that every `--json` answer carries `schema`. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md`, `crates/mzlab-cli/src/contract_tests.rs`.

**Done means.** the contract test passes for every command; schemas in `docs/schemi/` regenerated with their tool; changed fixtures listed. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
