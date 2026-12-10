Read docs/coda/BRIEF.md.

# SEARCH-MASS-PAIR: two masses typed in the search box give their difference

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
