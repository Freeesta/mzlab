Read docs/coda/BRIEF.md.

# RUN-DIGEST-REPORT: the run report of the site and the app carries no digest

**Goal.** A run on the page, in the app or in the CLI says in its `report.json` whether it equals another run, with one value.

**Why.** Follow-up of RUN-DIGEST: `flowrun/1` (`flow run --json`) ends with `digest`, the `results_digest` of `mzrun.md` over the outputs, and `flow verify A B` compares two of them. `report.json` (`run-report/2`, built by `flow::run_report_build` for site, app and CLI) and `prov.json` keep `ms` and have no digest, so a page run cannot be compared without the CLI.

**Read first.** `docs/agenti/mzrun.md` "Comparing two records"; `crates/mzlab-core/src/flow/run_report.rs`; `crates/mzlab-cli/src/flow_mzrun.rs` (`run_digest`).

**Done means.** Owner decision first (new bytes in `report.json`). Then a `digest` in `run-report/2`, the same value as `flowrun/1`, written by site and app alike with a parity test; `flow verify` accepts a `report.json`; schema and docs updated.

**Out of scope.** `prov.json` bytes; removing `ms` anywhere.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
