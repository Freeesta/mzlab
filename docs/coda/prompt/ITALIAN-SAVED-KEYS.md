Read docs/coda/BRIEF.md.

# ITALIAN-SAVED-KEYS: Italian keys `origine`, `tabella` in `flt.json`, `err.canali.unknown`,

**Goal.** No Italian word is left in saved formats or message keys.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. The `table.filter` report has `origine` and `tabella`; the keys `err.canali.unknown` (`exit.rs:53`) and `error.grafo.smiles` are Italian.

**Read first.** `crates/mzlab-cli/src/exit.rs`; the filter report; `mzlab/web/lang/en/`.

**Done means.** Get the owner's word first through the coordinator (a saved key changes bytes): rename with a reader that still accepts the old keys, schema and tests updated, e2e selectors follow. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
