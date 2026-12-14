# ISO-FIT-OUTPUTS: parts

The full prompts of the rows merged into `ISO-FIT-OUTPUTS` on 11 Dec 2026, unchanged. Archived after completion in [#4717](https://github.com/Freeesta/mzlab/pull/4717).

## ISO-TABLE-XLSX

**Goal.** Add `"format":"xlsx"` to the `iso-fit` request: the same rows and facts as `isofit_csv.rs`, written with the table writer the other xlsx exports use (find it from `mzlab/web/composizione.js` and its engine route). The answer is bytes: decide how `iso_fit`, rpc `isofit` and `ion fit` carry them (base64 member or a second export, as the existing xlsx routes do) and keep one function in `mzlab-core`. CLI: no new flag if the compact catalog cannot hold it (it is at 31,998 of 32,000 B; shorten other texts first if a flag is needed). Page: a second entry in the panel download menu and a button in `iso-table.js`. Measure the `librerie` module before and after (cap 614,400 B; LIB-WASM-ROOM may have to come first). Tests: Rust test of the sheet content, parity function = app = CLI = wasm byte for byte, e2e download.

**Read first.** `docs/agenti/isotope-fit.md`.

**Done means.** The file opens in a spreadsheet with numbers as numbers and the three places give the same bytes.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## ISO-FIT-FIGURE

**Goal.** (`raw isotopes --figure`) and `crates/mzlab-core/src/rawiso_fig.rs`. Add an SVG of the cluster to the `iso-fit` route (`"format":"svg"`): measured peaks, hollow theoretical sticks at their own m/z, the labels of the overlay (theoretical %, observed %, Δ), the legend with score and scale; texts through `note.iso.fit.fig.*` keys in `lang/`. Same bytes in site, app and CLI (`ion fit ... --set format=svg > fig.svg`, or `--figure PATH` if the catalog has room). Page: "Isotope comparison (SVG)" in the panel download menu. Measure the `librerie` module (cap 614,400 B). Tests: Rust test on a synthetic spectrum with known ratios, parity byte for byte, e2e download.

**Read first.** `docs/agenti/isotope-fit.md`, `docs/agenti/raw-access.md`.

**Done means.** The figure shows the same numbers as the table.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## ISO-FIT-BATCH

**Goal.** Study first, then build: one formula (or a list) compared with many spectra (the apex scans of the features of a table, or the same retention time in many files) and a table of scores per row. Measure the time of one `fit` on a typical scan and choose where it runs (feature module or CLI loop over `spectrum get`). Parity site = app = CLI and a CLI route with `--json`.

**Read first.** `docs/agenti/isotope-fit.md`.

**Done means.** A list of formulas against a feature table gives one row per pair with score, sticks found and mass shift.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## ISO-FIT-FROM-FILE

**Goal.** Today an agent runs `spectrum get FILE --rt T --json > s.json` then `ion fit s.json --set formula=...`. Add the one-step form in `crates/mzlab-cli/src/ion_fit_cmd.rs`: when the positional is a data file (not `.json`/`-`), read the spectrum with the same code `spectrum get` uses (`--rt`, `--scan`, `--ms-level` under `--set` to stay inside the 32,000 B catalog guard) and pass its points to `mzlab_core::isofit::fit_text`. Same bytes as the two-step form (test in `ion_fit_cmd_tests.rs` on a synthetic file from `tools/dati_sintetici.py`); CLI only, the site and the app already hold the spectrum.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The test is green, `docs/agenti/isotope-fit.md` and `cli.md` say it, and the compact listing is still under the guard.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
