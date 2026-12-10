# Who made a choice: `actor` in the logs

Every saved choice says who made it: `user` (a click or an edit of the chemist), `auto` (a default or a rule the program applied by itself), `agent` (the assistant, or an AI agent). The word is checked and written by the Rust (`crates/mzlab-core/src/actor.rs`); old files without it stay readable as they are.

## Operation log (`oplog/2`)
- `NB.ops` of the notebook and the `operations` of a `.mzflow` (`mzflow/1`): `WORKFLOW.logOp(op, details, actor = "user")` (`mzlab/web/workflow.js`) pushes the line at once and replaces it with the entry the Rust writes (`api/oplog`, op `lr_oplog`: `mzlab_core::actor::entry`), the same bytes in the site (engine `.wasm`, export `oplog_entry`) and the app (`rpc_lr.rs`).
- The entry is the canonical JSON `{actor, op, t, ...details}` (keys sorted, shortest numbers). Errors: `err.oplog.read`, `err.oplog.field` (`op`, `t`, `actor`, `details`, or a detail key that repeats one of them), `err.oplog.actor`.
- The version step is the key itself: a line with `actor` is `oplog/2`, a line without it is an `oplog/1` line of an older notebook, kept untouched (`actor::of` gives `None`). Readers of `mzflow/1` ignore keys they do not know.
- If the engine cannot answer, the pushed line stays, with the same keys (the log is a convenience and never blocks the action).
- `auto`: the `samples` snapshot added at export and the `session_snapshot` placeholder. `agent`: `flow_edit` (an edit of the plan by the assistant, the "by assistant" register of `flow/lazy/flow-llm.js`, whose rows also carry `actor`). `user`: everything else, `flow_undo` (Undo of an assistant edit) included.

## `mzrun/2` decisions
- A decision may carry `actor` (schema `docs/schemi/mzrun-2.json`). `mzrun::build` checks the word (`err.oplog.actor`) and writes `min_reader` 2 when any decision has one, so an older reader opens the file read-only (`error.newerFormat`) instead of dropping the key; a record without actors keeps `min_reader` 1 and its bytes.
- `mzrun::READER` = 2: `verify` and `migrate` read files of `min_reader` 1 and 2.

## Proof
- `crates/mzlab-core/src/actor.rs` (unit tests), `crates/mzlab-core/src/mzrun/tests.rs` (reader 2, the actor kept by `migrate`), `crates/mzlab-desktop/tests/parity_routes.rs` (`lr_oplog`: app and engine `.wasm` byte for byte, through `tests/test_parita_rotte_app.py`).

## Limits
- No CLI command writes an operation-log line: the CLI has no session log, and the agent catalog is at its size guard. The CLI route of the actor is `flow record` / `flow verify` (the decisions of `mzrun/2`); `flow record --decisions LOG` writes them (`mzrun::decisions`, `crates/mzlab-core/src/mzrun/decisions.rs`).
- LOG is a session log, JSON lines or one array. A line is a decision (`kind` tpdec|feature|role|param, `target`, `before`, `after`, optional `note_sha256`, `input_sha256`, `actor`) or an `oplog/2` entry with `op` `decision_<kind>` and the same keys.
- Other log lines are counted on stderr and left out; `seq` is the order. A bad entry is `err.mzrun.decision` (exit 3), an actor outside the three `err.oplog.actor`.
- The site and the app have no `flow record` route yet, so the same bytes there wait for those routes (`mzrun.md`, "Planned").
- `feature_decisions.csv` is AUDIT-ACTOR-CSV.
