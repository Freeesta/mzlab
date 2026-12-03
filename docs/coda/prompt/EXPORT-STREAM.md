Read docs/coda/BRIEF.md.

# EXPORT-STREAM: the text exports still hold the whole text, then copy it across the wasm boundary

**Goal.** A text export of a very large feature table is written to its destination in pieces (OPFS file on the site, file on disk in the app and CLI) instead of one `String`; the bytes do not change.

**Why.** After EXPORT-SHEET-MEMORY (`docs/agenti/measurements-rust.md`) `csv_semicolon` at 100,000 x 200 peaks at table + 311 MB for 326 MB of text, `xlsx_rows` at table + 496 MB for 519 MB. What remains is the full text in one `String` and its copy into the JS side.

**Read first.** `crates/mzlab-feat/src/export.rs`, `export_write.rs`, `export_mztab.rs`; `docs/agenti/export-data.md` (chunked exports, `dl()`, `export-worker.js`); `docs/agenti/memory.md`.

**Done means.** 1. The writers take a sink (`fmt::Write` or a chunk callback) so one code path feeds a `String` and a chunked destination. 2. Site, app and CLI give the same bytes (parity test, wasm leg failing, not skipping). 3. Peak of `csv_semicolon` at 100,000 x 200 measured before and after with `export_mem`. 4. Wasm sizes before and after, caps not raised.

**Out of scope.** What a cell holds; the xlsx zip itself.

**Follow-ups.** Closing step of the brief.
