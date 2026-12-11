# SEARCH-CALC-ANSWERS: parts

The full prompts of the rows merged into `SEARCH-CALC-ANSWERS` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/SEARCH-CALC-ANSWERS.md`.

## SEARCH-MASS-PAIR: two masses typed in the search box give their difference

**Goal.** A chemist compares two masses all day. Typing two numbers should answer at once, with no panel to open:
- `400.1 400.1023` or `ppm 400.1 400.1023` -> `Δ +0.0023 Da · +5.7 ppm` (signed, second minus first, ppm on the first);
- `305.1234 - 261.1336` (or `305.1234 261.1336` when the second is smaller by > 1 Da) -> `Δ 43.9898` and the existing "compatible with" rows for that Δ (neutral loss CO2, adduct shifts) from `mz-match/1`;
- `5 ppm 400` or `400 5 ppm` -> `±0.0020 Da (399.9980-400.0020)`; `0.002 Da 400` -> `±5.0 ppm`;
- `R 400 0.01` (m/z, FWHM) -> resolving power `40,000`; `R 70000 400` -> FWHM `0.0057`.
Every row has a copy action (value to the clipboard) and shows the rule used (`Δ = b - a`, `ppm = Δ/a·1e6`).

**Where.** A `pair` / `tolerance` / `resolution` reading in the Rust reader (`read/1` of TEXT-READ-CORE) and the rows from the `search/1` route (SEARCH-ROUTE-CLI) if merged, otherwise a small route `mass-pair/1`. CLI: the same answer from `mzlab-cli search` (or `ion pair A B --json` if search is not merged), exit codes pinned. No new panel. i18n keys under `pal.pair.*`.

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/calc-qui.js` (the m/z calculator already does Δ for one number), `crates/mzlab-core/src/search.rs`, `docs/agenti/number-fields.md`.

**Done means.** ≥ 20 invented cases in a parity test (site, app, CLI); e2e: typing `400.1 400.1023` shows the Δ row first, Enter copies; a range like `250.8-251.5` stays a range (the TEXT-READ-CORE rule: the second larger and within 5 Da is a range, not a pair) and the PR documents the rule.

**Out of scope.** Unit conversions (SEARCH-UNIT-CONVERT), formulas.

**Follow-ups.** Closing step of the brief. Estimated cost: small (one reading kind, one row type).

## SEARCH-UNIT-CONVERT: the conversions a lab does, typed in the search box

**Goal.** Raycast and Spotlight answer `10 km in mi`. A chemist needs concentrations and molar mass, so the answer must know the compound:
- `10 ng/mL caffeine in nM`, `10 ppb C8H10N4O2 to µM` -> `51.5 nM` with the molar mass used (average, from the formula or the name of the built-in database) shown;
- `ppb`, `µg/L`, `ng/mL`, `mg/kg`, `nM`, `µM`, `pmol/µL` among themselves (water assumed for ppb, written in the row);
- `dilute 1 mg/mL to 10 ng/mL in 1 mL` -> volumes of stock and solvent (C1V1 = C2V2), also serial steps `in 3 steps`;
- `5 µL/min 2.1 mm` -> linear velocity; `min to s`, `Da to mDa` (small set, no general unit engine).
Every row shows the formula used and copies the value.

**Where.** Rust module in `mzlab-core` (units table + molar mass from the existing formula code; average mass, not monoisotopic: say which in the row), route `convert/1`, CLI `mzlab-cli ion convert TEXT --json` (exit 0, 2 unknown unit). Reading `conversion` in the reader of TEXT-READ-CORE. Name -> formula through the name index of #4352.

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/calcola.js`, `docs/agenti/molecules.md`, `docs/agenti/number-fields.md`.

**Done means.** Parity test on ≥ 25 invented cases (each unit pair, one dilution, one ambiguous unit that must answer with both readings); e2e: the first row of `10 ng/mL caffeine in nM` is the value with its molar mass.

**Out of scope.** Currency, dates, general physics units.

**Follow-ups.** Closing step of the brief. Estimated cost: small-medium.

## SEARCH-SERIES-MDF: homologue series and mass-defect windows from the search box

**Goal.** For PFAS and surfactants the chemist types a mass and a repeating unit. Add:
- `CF2 series 412.9664`, `412.9664 +CF2` -> the homologues n = −5..+5 (m/z list), with a row per member found in the open files or table (`mz-where/1` if SEARCH-MZ-WHERE is merged) and one action "XIC of the series" (one panel, one trace per member);
- `CH2 series`, `C2H4O series` (any formula as unit);
- `kmd CF2 412.9664` -> its Kendrick mass and KMD (`kmd-calc.js` today is JS: the number must come from Rust), action "open KMD plot with this point";
- `mdf 0.90-0.99` or `mdf 0.90-0.99 m/z 200-800` -> a mass-defect-filtered chromatogram (as FreeStyle's mass defect filter): TIC of only the peaks whose mass defect is in range.

**Where.** Rust: series list and KMD in `mzlab-core` (reuse what HALO-HOMOLOG-GROUPS adds for CH2/CF2 if merged; do not write a second series code); `mdf-trace/1` route over the scans. CLI: `mzlab-cli ion series MZ --unit CF2 --json`, `mzlab-cli raw mdf FILE --md 0.90-0.99 --json` (or flags on existing commands if they fit the catalog guard). Readings `series`, `kmd`, `mdf` in the reader of TEXT-READ-CORE.

**Read first.** `mzlab/web/kmd.js`, `kmd-calc.js`, `pfas.js`, the `table.halogen` step (HALO-HOMOLOG-GROUPS, done in PR 4483), `mzlab/web/ricerca.js`, `docs/agenti/cli-agenti.md`.

**Done means.** Parity test on invented series and a synthetic file with a planted CF2 series; e2e: `412.9664 +CF2` lists the members found and the XIC action opens one panel; `mdf` gives a trace that differs from the TIC on the synthetic file; KMD numbers no longer computed in JS.

**Out of scope.** Automatic series detection over the whole table (HALO-HOMOLOG-GROUPS).

**Follow-ups.** Closing step of the brief. Estimated cost: medium.
