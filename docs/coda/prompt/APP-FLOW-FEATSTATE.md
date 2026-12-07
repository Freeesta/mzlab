Read docs/coda/BRIEF.md.

# APP-FLOW-FEATSTATE: the default Flow run in the app shows a raw `error.featState`

**Goal.** In the Linux desktop app, Flow tab, default plan (Import data, Build feature table) over synthetic HR or LR mzML files (`tools/measure_old_pc.py --write-data`): every node ends "done", but the results block under the canvas shows the raw key `error.featState` (`mzlab-ops/src/run/feat/state.rs`) instead of the table. Find which call reads the table as a hypotheses state, fix the cause, and make any error there go through `I18N.err` with its sentence.

**Why.** Found by APP-OLD-PC-MEASURE (`tools/measure_old_pc_app.py` writes the note in its table). The same plan through `mzlab-cli flow run` exits 0 with its CSV.

**Read first.** `docs/agenti/requirements.md` (Desktop app section), `docs/agenti/rust-desktop.md`, `mzlab/web/flow/`, `crates/mzlab-desktop/src/flow_run.rs`, `flow_tables.rs`.

**Done means.** The table opens after the default run in the app; a test in `crates/mzlab-desktop/tests/` or `tests/e2e_shim.py` pins it; `measure_old_pc_app.py --size small --configs 4c:0:1` shows no note.

**Out of scope.** New CI jobs.

**Follow-ups.** Closing step of the brief.
