Read docs/coda/BRIEF.md.

# RT-DRIFT-OPTIONS: the limits of the estimate drift as options

**Goal.** `estimate` takes the minimum shift (`moved`, default 0.1 min) and the RT search window (`search`, default 1 min) of the drift from the command line, not only from the `drift` object of the request body.

**Why.** Thresholds are parameters with their defaults printed; the drift member prints them, but a user or agent of the CLI cannot change them.

**Read first.** `docs/agenti/estimate.md` (RT drift), `crates/mzlab-core/src/estimates_drift.rs`, `crates/mzlab-cli/src/estimate_cmd.rs`, `docs/agenti/cli-catalog.md`. Start with `grep -n 'estimate' docs/agenti/INDICE.md`.

**Already on main (check, then code).** The route reads `{"drift": {"min", "search"}}` and prints both numbers in `drift`; the CLI passes neither.

**Done means.** 1. Two options of `estimate` (names short, `--help` and the schema text updated) passed to the route; site, app and CLI give the same bytes (`parity_estimate.rs`). 2. The compact `commands --json` stays under its guard: the headroom is tiny, so free bytes elsewhere first (shorter text, not a raised guard). 3. A test that a larger `moved` removes the proposal.

**Out of scope.** New measures; applying the warp.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
