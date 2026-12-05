Read docs/coda/BRIEF.md.

# AUDIT-ACTOR-RECORD: The run record carries the decisions and who made them

**Goal.** The `decisions` of an `mzrun/2` record are filled, each with its `actor` (`user`, `auto`, `agent`): from the Flow session (the user's role, parameter and review choices, the assistant's edits) and from the CLI (`flow record --decisions FILE`, `--json`, same bytes as the site and the app).

**Why.** AUDIT-ACTOR-LOG put `actor` in the operation log (`oplog/2`) and in the `mzrun/2` decision schema (`min_reader` 2 when one is present), but `flow record` still writes `decisions: []` and no site route builds a record (`docs/agenti/mzrun.md`, "Planned").

**Read first.** `docs/agenti/actor.md`, `docs/agenti/mzrun.md`, `crates/mzlab-core/src/mzrun/build.rs`, `crates/mzlab-cli/src/flow_mzrun.rs`, `crates/mzlab-core/src/actor.rs`.

**Already on main.** `mzlab_core::actor` (`Actor`, `of`, `entry`), `mzrun::READER` = 2, `build` checks the actor of each decision.

**Done means.** 1. A decision list from the session's log (`oplog/2` lines to `{seq, kind, target, before, after, actor}`) built in Rust. 2. The CLI flag, listed in the agent catalogs inside the size guards (needs catalog room first). 3. Site, app and CLI the same bytes; old records stay readable.

**Out of scope.** `feature_decisions.csv` (AUDIT-ACTOR-CSV).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
