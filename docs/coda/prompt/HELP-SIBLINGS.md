Read docs/coda/BRIEF.md.

# HELP-SIBLINGS: `dad *`, `msn lib *`, `sample design *`, `llm tools`, `llm replay`, `f

**Goal.** Each subcommand has its own help, and `sample table` takes `--json` and `--out`.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. Siblings share one help text each; `sample table --json`: exit 2 "unknown option --json" (its answer is JSON) and it has no `--out`, while `sample design propose` has one.

**Read first.** `crates/mzlab-cli/src/` help texts; `docs/agenti/cli-agenti.md`.

**Done means.** One help per subcommand; `sample table` accepts `--json` and `--out`; help snapshots regenerated with their tool; catalog guards not raised. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
