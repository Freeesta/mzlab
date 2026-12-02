Read docs/coda/BRIEF.md.

# CATALOG-CAP-DRIFT: compact `commands --json` is 33,172 B

**Goal.** The docs and the test of the compact catalog agree on one cap.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. `catalog_tests.rs:422` asserts `< 34_000`; `cli-agenti.md:94`, `cli-catalog.md:3,6,10`, `INDICE.md:31` and queue prompts say 33,000 B.

**Read first.** `crates/mzlab-cli/src/catalog_tests.rs`; `docs/agenti/cli-catalog.md`; `tools/controlla.py`.

**Done means.** First get the owner's word through the coordinator: either the docs say the real cap, or the catalog is shortened (never an existing summary) to fit 33,000 B. Docs and `tools/controlla.py` agree; the guard is never raised without the word. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
