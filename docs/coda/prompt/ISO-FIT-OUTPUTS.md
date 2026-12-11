Read docs/coda/BRIEF.md.

# ISO-FIT-OUTPUTS: more ways out of `ion fit`

**Goal.** One chat, one PR, 4 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/ISO-FIT-OUTPUTS.md`; read it first.

1. **ISO-TABLE-XLSX**: Add `"format":"xlsx"` to the `iso-fit` request: the same rows and facts as `isofit_csv.rs`, written with the table writer the other xlsx exports use (find it from `mzlab/web/composizione.js` and its engine route). The answer is bytes: decide how `iso_fit`, rpc `isofit` and `ion fit` carry them (base64 member or a second export, as the existing xlsx routes do) and keep one function in `mzlab-core`. CLI: no new flag if the compact catalog cannot hold it (it is at 31,998 of 32,000 B; shorten other texts first if a flag is needed).
2. **ISO-FIT-FIGURE**: (`raw isotopes --figure`) and `crates/mzlab-core/src/rawiso_fig.rs`. Add an SVG of the cluster to the `iso-fit` route (`"format":"svg"`): measured peaks, hollow theoretical sticks at their own m/z, the labels of the overlay (theoretical %, observed %, Δ), the legend with score and scale; texts through `note.iso.fit.fig.*` keys in `lang/`. Same bytes in site, app and CLI (`ion fit ... --set format=svg > fig.svg`, or `--figure PATH` if the catalog has room). Page: "Isotope comparison (SVG)" in the panel download menu. Measure the `librerie` module (cap 614,400 B).
3. **ISO-FIT-BATCH**: Study first, then build: one formula (or a list) compared with many spectra (the apex scans of the features of a table, or the same retention time in many files) and a table of scores per row. Measure the time of one `fit` on a typical scan and choose where it runs (feature module or CLI loop over `spectrum get`). Parity site = app = CLI and a CLI route with `--json`.
4. **ISO-FIT-FROM-FILE**: Today an agent runs `spectrum get FILE --rt T --json > s.json` then `ion fit s.json --set formula=...`. Add the one-step form in `crates/mzlab-cli/src/ion_fit_cmd.rs`: when the positional is a data file (not `.json`/`-`), read the spectrum with the same code `spectrum get` uses (`--rt`, `--scan`, `--ms-level` under `--set` to stay inside the 32,000 B catalog guard) and pass its points to `mzlab_core::isofit::fit_text`. Same bytes as the two-step form (test in `ion_fit_cmd_tests.rs` on a synthetic file from `tools/dati_sintetici.py`);

**Read first.** `docs/coda/parti/ISO-FIT-OUTPUTS.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: ISO-FIT-OUTPUTS`.
