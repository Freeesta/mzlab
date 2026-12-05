Read docs/coda/BRIEF.md.

# EXPORT-STREAM-APP: the app's mzFinder table export is still one text over the RPC

**Goal.** In the desktop app, a table file that mzFinder exports (`feat/table` with `kind` `export`, `crates/mzlab-desktop/src/feat.rs`) reaches its file in pieces, as the site's `.wasm` `export_table` sink and the flow steps `export.table_csv`/`export.mztab` (`flow_export::export_file`) already do; the bytes do not change.

**Why.** EXPORT-STREAM moved the flow exports to disk in pieces (`csv_semicolon` at 100,000 x 200: +311 MB -> +1 MB, `docs/agenti/measurements-rust.md`). The app route still builds `table_file` as one `String`, sends it whole as the RPC body and the page holds it again before `dl()`.

**Read first.** `crates/mzlab-desktop/src/feat.rs` (`"export"`), `protocol.rs` (`rpc_route`, `Answer`), `TP_Mine/js/36_feature_qc.js` (`openNative`, `file:`), `TP_Mine/files/feat-desktop-pool.js`; `docs/agenti/export-data.md` (chunked exports).

**Done means.** 1. The app writes the file through `table_file_to` in pieces (to the file the user picks, or a temporary file the page reads by ranges), never one `String`. 2. Same bytes as the site and `table_file` (parity test). 3. Peak measured before and after. 4. No `.wasm` change, or sizes before and after.

**Out of scope.** The cells; the xlsx zip; the flow exports (done).

**Follow-ups.** Closing step of the brief.
