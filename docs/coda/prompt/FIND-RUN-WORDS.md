Read docs/coda/BRIEF.md.

# FIND-RUN-WORDS: `commands --find` misses `flow record`, `verify`, `command` for "repla

**Goal.** `commands --find` reaches the run commands, the exports and a worked plan by the words an agent uses.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. "replay a run": top hit `llm replay`, never `flow record`, `flow verify`, `flow command`. "excel", "xlsx": exit 5 `err.cli.find.none`. "make a plan": `flow steps`, no worked plan; `docs/recipes/*.mzflow.json` is not reachable from the binary; no call turns a `param-proposal/1` of `llm params` into `--set` lines.

**Read first.** `crates/mzlab-cli/src/catalog/related.rs`, `find_tests.rs`; `docs/agenti/for-agents.md`.

**Done means.** Task words and `see_also` for the three cases, tested in `find_tests.rs`; a call that lists and prints a recipe (embedded, parity with the site) and one that turns a proposal into `--set` lines. Catalog guards are not raised: compact `commands --json` < 34,000 B, `flow steps --compact` < 20,500 B; make room first. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
