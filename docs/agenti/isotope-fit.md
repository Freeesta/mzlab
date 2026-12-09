# `ion fit`: the isotope pattern of a formula against one measured spectrum (`iso-fit/1`)

One function, `mzlab_core::isofit::fit_text(request)`, answers the same bytes in the three places:
- CLI: `mzlab-cli ion fit SPEC.json|- [--set NAME=VALUE,...]` (`crates/mzlab-cli/src/ion_fit_cmd.rs`); the spectrum is the answer of `spectrum get` (`points`) or `{"mz":[..],"y":[..]}`, and may carry the other request members; `--set formula=F,adduct=A,...` gives or replaces them. `spectrum get f.mzML --rt 6,7 | ion fit - --set 'formula=F,adduct=[M+H]+'`.
  Exit 1 an ion that cannot be (`err.iso.adductTooMany`, `err.iso.element`), 2 usage (formula, adduct name, parameter), 4 an unreadable spectrum. One operand and `--set` only: the compact `commands --json` is at its byte guard, and a row with FORMULA and ADDUCT operands did not fit.
- app: rpc op `isofit` (`request`), `crates/mzlab-desktop/src/rpc.rs`.
- site: `iso_fit(request)` of the library `.wasm` (`mzlab-lib-wasm`, module `librerie`: it has room and already compares spectra), op `isofit` of `libreria-worker.js`.
- Parity: `crates/mzlab-desktop/tests/parity_iso_fit.rs` (app = function = CLI, and the `.wasm` through `tests/test_iso_fit_wasm.py`). Schema `docs/schemi/iso-fit-1.json`.
- No interface draws it yet: the overlay of the spectrum panel still computes its own circles (`drawIsoUnit` in `spettro.js`, `drawIso` in `hr.js`); queue row `ISO-OVERLAY-ONE` replaces them with this answer. Study: the isotope overlay study in `docs/studies/`.

## Request
`{"formula","adduct","mz":[..],"y":[..]}` or `"points":[[mz,y],..]`, plus any of: `mode` `unit` (default) | `hr`; `kind` `auto` (default) | `profile` | `centroid`; `scale` `fit` (default) | `mono`; numbers above zero `min_rel` 1, `tol_da` 0.5, `tol_ppm` 5, `margin` 1.5 (unit) or 0.5 (hr), `sigma_da` 0.2, `sigma_ppm` 3, `sigma_int` 0.1; in `hr` at most one width: `r200` (0, the default, = the whole fine structure), `width_da`, `width_ppm`.
An unknown member is `err.iso.fit.param`, a bad value `err.iso.fit.value`, missing or unreadable points `err.iso.fit.input`, no formula or adduct `err.iso.fit.ion`. The CLI gives every member but the points with `--set` (`err.iso.fit.set`).

## What it does (`isofit.rs`, `isofit_peaks.rs`, `isofit_json.rs`)
1. **Sticks.** One convolution for both modes, `isoscore::fine_pattern_cut` (no cut above M). `unit`: its isotopologues summed per nominal mass (`off`) at their mean m/z, with the limits of `ion pattern` (0.05 %, 40 units): the sticks of `ionpattern::unit_pattern`, checked by a test, without a second convolution in the library `.wasm` (it would not fit under the cap). `hr`: neighbours closer than the width at their m/z merged (the rule `HR.mergeBy` of the page had; `r200` falls with the square root of m/z). Sticks under `min_rel` % of the highest are left out.
2. **Observed peaks**, only inside the window (first stick - `margin` to last stick + `margin`). Centroid points are peaks as they are. A profile gives one peak per apex (a point no point within half a peak width exceeds; half width 0.25 Da / |z| at unit resolution, half the width asked at high resolution) with the intensity-weighted m/z of the contiguous points at or above half its height.
   `kind` `auto` calls the points a profile when their median spacing is under that half width; the answer says which and why (`kind.source` `spacing`, `median_step_da`). In `hr` without a width the points are centroids unless the caller says `profile`.
3. **Pairing.** The highest sticks choose first; a peak is taken once. `unit`: the most intense peak within `tol_da` / |z| (a quadrupole scale may sit tenths off). `hr`: the closest within `tol_ppm` (15N sits a few mDa from 13C). The pattern is never moved onto the peaks: the shift is `d_mz_da` / `d_mz_ppm` of each stick.
4. **Scale** (`scale.factor`, spectrum units per 1 % of the pattern; `scale.how`): `fit` = least squares over the sticks found; `mono` = M alone when it was found; `window_top` when nothing was found. `rel_obs` = `int_obs` / factor; `d_rel` in percentage points, `d_rel_pct` relative to the stick.
5. **Unexplained**: unused observed peaks between the first and the last stick (plus the tolerance) at or above `min_rel`.
6. **Window** (`mz0`, `mz1`, `y_top`): what an interface zooms on, so site and app zoom alike.
7. **Score** 0-1, evidence and not a verdict: the mean over sticks and unexplained peaks of mass term x intensity term (Gaussian in Da x |z| or in ppm; log-normal in intensity, the form of `isoscore`), 0 for a stick not found and for an unexplained peak; `mass` and `intensity` are the means of each term over the sticks found.
8. **Warnings** (`warn.iso.fit.noMono`, `warn.iso.fit.fewSticks`) in the document and, from the CLI, on stderr; never an error. `params` lists every parameter of the mode with its value and `source` (`given` | `default`).

## Not done here
- The spectrum of a raw file in the same call (`ion fit FILE --rt A,B`): today `spectrum get FILE --rt A,B | ion fit - --set ...`.
- Several adducts or a charge distribution in one answer (the Bench form): one request per ion.
- A saturated detector is not detected (the points carry no flag for it).
- `--dry-run`: the function reads no file and runs in microseconds; a bad request is refused with its key before any work.
