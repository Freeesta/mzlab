Read docs/coda/BRIEF.md.

# STATS-NOTHING-COMPARED: `table.stats@1` ends `ok` with one unnamed group, no comparison and no

**Goal.** A `table.stats` run that compares nothing says so in `flowrun/1`.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. With the design of `sample design propose` the step ends `ok`; the report has `groups:[{"name":"","n":6}]`, `comparisons:[]`, `anova.refused:"fewReplicates"`, and no warning.

**Read first.** `crates/mzlab-feat/src/stat/compare.rs`; the `table.stats` step; `docs/agenti/cli-passi.md`.

**Done means.** A warning (key, params, hint naming the factor column to set) in `flowrun/1` when no comparison was made; the step stays `ok`; a test with a one-group table; the site shows it too (parity). `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
