Read docs/coda/BRIEF.md.

# TP-LINK-FILTERED: tp.link reads a registry made with the formula filter and an observed M+2/M

**Goal.** `tp.link` and `tp.filter` accept the `hypotheses/3` of a `tp.generate` run with `formula_filter`, including one whose `m2_ref` came from a `raw-isotopes/1` record (`m2_file`, `m2_sigma` in the `filter` block).

**Why.** `link_evidence` (`crates/mzlab-ops/src/run/feat/run_tp.rs`) regenerates the registry under the default parameters and compares bytes, so a filtered registry, with or without an `isotopes` record, stops the chain.

**Read first.** `docs/agenti/mzfeat-tp.md` (formula filter, observed M+2/M), `docs/agenti/cli-passi.md` (`tp.generate`, `tp.link`), `crates/mzlab-feat/src/hypo/m2obs.rs`, `crates/mzlab-cli/src/flow_link.rs`.

**Already on main (re-check before coding).** The `filter` block and the `isotopes` input of `tp.generate`; `tp.link` already reads steps, cap, log and the typed-filter parameters from the registry (TP-LINK-GENERATIONS); what is left is `m2_file`, the filter with an observed M+2/M record.

**Done means.** 1. The check accepts a registry whose `filter` block says how it was made and still refuses one no run could have made; default bytes unchanged. 2. wasm + native + CLI byte test. 3. Agent docs.

**Out of scope.** Choosing the filter thresholds; new rules.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
