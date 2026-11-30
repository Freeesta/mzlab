Read docs/coda/BRIEF.md.

# PHONE-TRACES-SITE: The page writes the traces file of a table

**Goal.** A button in the table view (and the table export of a Flow run) saves `T.mztraces` (`row_traces_set/1`) beside the `.mzfeat` in OPFS and as a download, from the `.mzidx` of the series the page holds.

**Why.** PHONE-TRACES made the phone viewer draw the XIC, MS1 and MS2 charts from a `.mztraces` file, but only the CLI writes it. The wasm route `table_row_traces_set` (module `table`) exists and is byte-tested against the app and the CLI; the page has no call for it. A phone user who ran the Flow on the site cannot get the file without a terminal.

**Read first.** `docs/agenti/mzfeat-table.md` (traces file for a phone), `docs/agenti/mzfeat-table-view.md` (phone viewer), `TP_Mine/files/feat-worker.js`, `TP_Mine/files/feat-desktop-pool.js` (the worker and app routes of `table_row`, `table_row_traces`), `mzlab/web/telefono-tabelle.js` (`readTraces`).

**Already on main (re-check before coding).** `table_row_traces_set` in `crates/mzlab-feat-table-wasm`, `feat/table` kind `row_traces_set` in the app, `mzlab-cli table row --id LIST|all --traces --index DIR --out T.mztraces`; the phone viewer reads the file matched by the SHA-256 of its header.

**Done means.** 1. Worker and desktop-pool calls `rowTracesSet` over the `.mzidx` of the table's series, with progress and a stop. 2. A control in the table view (tooltip one sentence, text through `lang/` keys) writes the file beside the table in OPFS and offers it as a download; the phone viewer finds it in OPFS without the picker. 3. e2e at 390 px and desktop width; no trace computed in JS.

**Out of scope.** Editing on the phone; a new `.wasm` module (the route exists; keep the module cap rule).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
