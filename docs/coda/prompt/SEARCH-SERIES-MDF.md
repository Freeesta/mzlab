Read docs/coda/BRIEF.md.

# SEARCH-SERIES-MDF: homologue series and mass-defect windows from the search box

**Goal.** For PFAS and surfactants the chemist types a mass and a repeating unit. Add:
- `CF2 series 412.9664`, `412.9664 +CF2` -> the homologues n = −5..+5 (m/z list), with a row per member found in the open files or table (`mz-where/1` if SEARCH-MZ-WHERE is merged) and one action "XIC of the series" (one panel, one trace per member);
- `CH2 series`, `C2H4O series` (any formula as unit);
- `kmd CF2 412.9664` -> its Kendrick mass and KMD (`kmd-calc.js` today is JS: the number must come from Rust), action "open KMD plot with this point";
- `mdf 0.90-0.99` or `mdf 0.90-0.99 m/z 200-800` -> a mass-defect-filtered chromatogram (as FreeStyle's mass defect filter): TIC of only the peaks whose mass defect is in range.

**Where.** Rust: series list and KMD in `mzlab-core` (reuse what HALO-HOMOLOG-GROUPS adds for CH2/CF2 if merged; do not write a second series code); `mdf-trace/1` route over the scans. CLI: `mzlab-cli ion series MZ --unit CF2 --json`, `mzlab-cli raw mdf FILE --md 0.90-0.99 --json` (or flags on existing commands if they fit the catalog guard). Readings `series`, `kmd`, `mdf` in the reader of TEXT-READ-CORE.

**Read first.** `mzlab/web/kmd.js`, `kmd-calc.js`, `pfas.js`, `docs/coda/prompt/HALO-HOMOLOG-GROUPS.md`, `mzlab/web/ricerca.js`, `docs/agenti/cli-agenti.md`.

**Done means.** Parity test on invented series and a synthetic file with a planted CF2 series; e2e: `412.9664 +CF2` lists the members found and the XIC action opens one panel; `mdf` gives a trace that differs from the TIC on the synthetic file; KMD numbers no longer computed in JS.

**Out of scope.** Automatic series detection over the whole table (HALO-HOMOLOG-GROUPS).

**Follow-ups.** Closing step of the brief. Estimated cost: medium.
