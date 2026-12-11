Read docs/coda/BRIEF.md.

# SEARCH-CALC-ANSWERS: the search box computes

**Goal.** One chat, one PR, 3 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/SEARCH-CALC-ANSWERS.md`; read it first.

1. **SEARCH-MASS-PAIR**: A chemist compares two masses all day. Typing two numbers should answer at once, with no panel to open: - `400.1 400.1023` or `ppm 400.1 400.1023` -> `Δ +0.0023 Da · +5.7 ppm` (signed, second minus first, ppm on the first); - `305.1234 - 261.1336` (or `305.1234 261.1336` when the second is smaller by > 1 Da) -> `Δ 43.9898` and the existing "compatible with" rows for that Δ (neutral loss CO2, adduct shifts) from `mz-match/1`; - `5 ppm 400` or `400 5 ppm` -> `±0.0020 Da (399.9980-400.0020)`; `0.002 Da 400` -> `±5.0 ppm`; - `R 400 0.01` (m/z, FWHM) -> resolving power `40,000`; `R 70000 400` -> FWHM `0.0057`. Every row has a copy action (value to the clipboard) and shows the rule used (`Δ = b - a`, `ppm = Δ/a·1e6`).
2. **SEARCH-UNIT-CONVERT**: Raycast and Spotlight answer `10 km in mi`. A chemist needs concentrations and molar mass, so the answer must know the compound: - `10 ng/mL caffeine in nM`, `10 ppb C8H10N4O2 to µM` -> `51.5 nM` with the molar mass used (average, from the formula or the name of the built-in database) shown; - `ppb`, `µg/L`, `ng/mL`, `mg/kg`, `nM`, `µM`, `pmol/µL` among themselves (water assumed for ppb, written in the row); - `dilute 1 mg/mL to 10 ng/mL in 1 mL` -> volumes of stock and solvent (C1V1 = C2V2), also serial steps `in 3 steps`; - `5 µL/min 2.1 mm` -> linear velocity; `min to s`, `Da to mDa` (small set, no general unit engine). Every row shows the formula used and copies the value.
3. **SEARCH-SERIES-MDF**: For PFAS and surfactants the chemist types a mass and a repeating unit. Add: - `CF2 series 412.9664`, `412.9664 +CF2` -> the homologues n = −5..+5 (m/z list), with a row per member found in the open files or table (`mz-where/1` if SEARCH-MZ-WHERE is merged) and one action "XIC of the series" (one panel, one trace per member); - `CH2 series`, `C2H4O series` (any formula as unit); - `kmd CF2 412.9664` -> its Kendrick mass and KMD (`kmd-calc.js` today is JS: the number must come from Rust), action "open KMD plot with this point"; - `mdf 0.90-0.99` or `mdf 0.90-0.99 m/z 200-800` -> a mass-defect-filtered chromatogram (as FreeStyle's mass defect filter): TIC of only the peaks whose mass defect is in range.

**Read first.** `docs/coda/parti/SEARCH-CALC-ANSWERS.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: SEARCH-CALC-ANSWERS`.
