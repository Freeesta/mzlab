Read docs/coda/BRIEF.md.

# ISO-MATCH-TABLE: the numbers of the isotope comparison, on screen and in a file

**Goal.** With a pattern drawn on a spectrum, the user reads and downloads the comparison: one row per theoretical stick with theoretical and observed m/z and %, the errors, and the unexplained peaks; the figure of the panel carries the legend and the score. Study: `docs/studies/ISOTOPE_OVERLAY_STUDY.md`.

**Read first.** `docs/agenti/raw-access.md` (`raw isotopes --figure`: one SVG from the route, same bytes everywhere), `crates/mzlab-core/src/rawiso_fig.rs`, the answer `iso-fit/1` of `ISO-MATCH-ENGINE`, `mzlab/web/composizione.js` (a table with xlsx download), the download menu of a panel (`dlMenu`), `docs/agenti/actions.md`.

**Scope.**
- A table under the legend of the spectrum panel (collapsed by default, one click or the right-click entry "Isotope comparison table"): columns stick (M, M+1, …), theoretical m/z, observed m/z, Δ Da (and ppm at high resolution), theoretical %, observed %, Δ points, found; then the unexplained peaks; then scale, score and its terms, formula, adduct, scan or time range, file. A click on a row centres the zoom on that stick.
- Download from the panel menu: CSV and xlsx of the table written by the engine (`format=csv|xlsx` of `api/iso_fit` or the existing table writer; same bytes in site, app and CLI: `mzlab-cli ion fit ... --out PATH`), with the mzLab citation line where the other report outputs have it.
- Figure: `figure=1` of the route answers an SVG of the cluster with both series, the labels and the table numbers (pattern of `rawiso_fig`; texts `note.iso.fit.fig.*` in `lang/`), `--figure PATH` in the CLI; the panel download offers it.

**Tests.** Rust tests of the table and the figure on a synthetic spectrum with known ratios; parity site = app = CLI byte for byte for CSV, xlsx and SVG (the wasm leg fails in CI without its tools); e2e: the table opens, a row click moves the zoom, the downloads save files with the route's bytes; axe passes.

**Done means.** Every number on screen is a field of the route; the files are the same from the three places; module sizes in the PR body.

**Out of scope.** Batch comparison over many files or features (a separate idea: propose it as a follow-up with its measure).

**Follow-ups.** Closing step of the brief.
