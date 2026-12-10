Read docs/coda/BRIEF.md.

# ISO-TABLE-XLSX

**Goal.** Add `"format":"xlsx"` to the `iso-fit` request: the same rows and facts as `isofit_csv.rs`, written with the table writer the other xlsx exports use (find it from `mzlab/web/composizione.js` and its engine route). The answer is bytes: decide how `iso_fit`, rpc `isofit` and `ion fit` carry them (base64 member or a second export, as the existing xlsx routes do) and keep one function in `mzlab-core`. CLI: no new flag if the compact catalog cannot hold it (it is at 31,998 of 32,000 B; shorten other texts first if a flag is needed). Page: a second entry in the panel download menu and a button in `iso-table.js`. Measure the `librerie` module before and after (cap 614,400 B; LIB-WASM-ROOM may have to come first). Tests: Rust test of the sheet content, parity function = app = CLI = wasm byte for byte, e2e download.

**Read first.** `docs/agenti/isotope-fit.md`.

**Done means.** The file opens in a spreadsheet with numbers as numbers and the three places give the same bytes.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
