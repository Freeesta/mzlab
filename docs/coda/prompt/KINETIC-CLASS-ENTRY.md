Read docs/coda/BRIEF.md.

# KINETIC-CLASS-ENTRY: Class counts on the entry of the feature table list

**Goal.** The entry of the table that `table.kinetic_class@1` writes (KINETIC-CLASS-TABLE) in the list «Feature tables» shows the class counts (bell, rising, decreasing, background) beside rows and files, as the Flow card of the step already does. Rows are never removed; the counts are read from `counts` of `kinetic-class/1`, never computed in JS.

**Why.** mzflow study: `docs/studies/MZFLOW_SCREENS.md` §B, the finished card and its table entry. The card is done (`flow/lazy/flow-kinclass-card.js`); the list has no entry for the step today because it lists `.mzfeat` files and the step writes only the report.

**Read first.** `flow/lazy/flow-tables.js`, `flow/lazy/flow-kinclass-card.js`, `docs/schemi/tables-1.json`, `crates/mzlab-feat/src/tables.rs` (`tables/1`, one entry per `.mzfeat`), `mzlab-cli flow tables`.

**Already on main (re-check before coding).** The card of the step; the `tables/1` entry with name, step, rows, files, polarity, status and time; the route `flow/live/tables` of the app and the wasm `table_entry` of the site.

**Done means.** 1. The `tables/1` entry of that table carries the counts (an optional key, so no existing bytes change), from Rust, the same bytes in the site, the app and `flow tables --json`; schema regenerated. 2. The list draws them with `lang/` keys. 3. An e2e check on a synthetic table (pattern: `tests_e2e/e2e_flow_kinclass_card.py`) and a parity test of the three routes.

**Out of scope.** Drawing the curves (FEATURE-KINETICS).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
