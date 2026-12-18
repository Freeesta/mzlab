# Neutral loss of a measured Δm/z and the related ions of an MS1 ion (#5717)

One engine, `mz-match/1` (`crates/mzlab-core/src/search.rs`, `search_related.rs`): the site asks `POST api/ricerca` (lazy `.wasm` `search`), the app `lr_ricerca`, the CLI `mzlab-cli ion match`. Same request, same bytes. Candidates and hypotheses only.

## Request (new optional members; without them the answer is byte for byte the old one)
- `z`: the charge of the measured pair. Absent = old reading. `0` = unknown: the answer keeps the signed `x` (Δm/z), has `z` and `neutral_da` null, `reason:"charge_unknown"`, no hits. `n` 1..10: the loss is |x| · n; each loss hit carries `formula`, `neutral_da` and `ambiguous` (more than one formula in the window); `error_mda` and signed `error_ppm` are on the neutral mass; at low resolution the window is ±0.5 Da per charge and no error is written. Adduct shifts and contaminants only at n = 1.
- No `losses`, `adducts` or `contam`: the built-in tables of the search box are used (`with_tables`).
- `peaks` `{mz:[..], i:[..]}` adds `related`: the peaks of that spectrum where an adduct or dimer of `x` (read as [M+H]+, or [M-H]- with `pol:"-"`), an in-source fragment of `x` (x minus a loss) or a heavier ion that `x` could come from (x plus a loss) would sit, within `tol_mda` (HR) or 0.5 Da. Each row: expected and observed m/z, mass error, share of the selected peak, `hypothesis:true`.
- `traces` `{rt, sel, ions:[{id, kind, y}]}` adds, per row with a trace, `apex_diff` (same unit as `rt`) and `r` (Pearson). Without traces no time claim is made: a mass relation or a coincident RT alone is never evidence.

## CLI
`mzlab-cli ion match X [--tables FILE] [--spectrum FILE|-] [--traces FILE] [--set hr=1 mda=N ppm=N pol=+|- z=N]`. `--spectrum` takes a `spectrum get` document (`points`) or `mz` and `y`. No new command: the catalog stays under its guard.

## Page (`mzlab/web/spettro-perdita.js`, lazy)
- Ruler on: a drag from one peak to another is a measure, the readout shows the signed Δm/z live; Enter on the focused peak is the click; `P` starts from the precursor of an MS2.
- The line after the scan line shows Δm/z, the charge (default 1, right-click menu: 1, 2, 3, unknown) and the candidate losses with signed ppm; "more than one formula fits" when ambiguous.
- Right click on an MS1 peak: "Related ions of m/z …": a table with relation, ion, m/z, ppm, share, apex difference and r (traces from `api/xic` of the same file).

Tests: `crates/mzlab-core/src/search/tests.rs` (H2O, CO2, SO3, HCl, z = 2, ambiguous, unknown charge, related), `crates/mzlab-cli/src/match_mz_tests.rs`, `tests_e2e/e2e_spettro_perdita.py`.
