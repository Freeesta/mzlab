Read docs/coda/BRIEF.md.

# PHONE-TRACES: Charts in the phone viewer

**Goal.** In the read-only phone view (`mzlab/web/telefono-tabelle.js`) the XIC and spectrum slots draw their charts, from traces that travel with the table, not from `.mzidx` files.

**Why.** PHONE-VIEWER shows the facts of each slot (`feature-slots/1`) but a phone holds no `.mzidx`, so the charts of `TPRIGA` (`row_traces/2`: XIC per file, MS1 at the apex, MS2) are missing and the slot says so. Mockup: `docs/studies/MZFLOW_SCREENS.md` §E.

**Read first.** `mzlab/web/telefono-tabelle.js`, `TP_Mine/js/44_tp_riga.js` (`parts`), `docs/agenti/mzfeat-table.md` (`row_traces/2`, `table row --traces`), `docs/agenti/mzfeat-table-view.md`.

**Already on main (re-check before coding).** `table row T.mzfeat --id N --traces --index DIR` prints `row_traces/2` from the `.mzidx` of the series; the page and the app compute it with the same Rust function.

**Done means.** 1. A Rust and CLI route writes the `row_traces/2` of chosen features (or all) beside the table as one file the phone can read; parity test site = app = CLI. 2. The phone view loads that file and draws the chart with the existing `TPRIGA` parts and its data table (`TDATI`); no trace computed in JS. 3. e2e at 390 px.

**Out of scope.** Editing on the phone; running any step there.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
