# `ion fit`: the isotope pattern of a formula against one measured spectrum (`iso-fit/1`)

One function, `mzlab_core::isofit::fit_text(request)`, answers the same bytes in the three places:
- CLI: `mzlab-cli ion fit SPEC.json|- [--set NAME=VALUE,...]` (`crates/mzlab-cli/src/ion_fit_cmd.rs`); the spectrum is the answer of `spectrum get` (`points`) or `{"mz":[..],"y":[..]}`, and may carry the other request members; `--set formula=F,adduct=A,...` gives or replaces them. `spectrum get f.mzML --rt 6,7 | ion fit - --set 'formula=F,adduct=[M+H]+'`.
  Exit 1 an ion that cannot be (`err.iso.adductTooMany`, `err.iso.element`), 2 usage (formula, adduct name, parameter), 4 an unreadable spectrum. One operand and `--set` only: the compact `commands --json` is at its byte guard, and a row with FORMULA and ADDUCT operands did not fit.
- app: rpc op `isofit` (`request`), `crates/mzlab-desktop/src/rpc.rs`.
- site: `iso_fit(request)` of the library `.wasm` (`mzlab-lib-wasm`, module `librerie`: it has room and already compares spectra), op `isofit` of `libreria-worker.js`.
- Parity: `crates/mzlab-desktop/tests/parity_iso_fit.rs` (app = function = CLI, and the `.wasm` through `tests/test_iso_fit_wasm.py`). Schema `docs/schemi/iso-fit-1.json`.
- Interface: the overlay of the spectrum panel (`iso-overlay.js`, below). Study: the isotope overlay study in `docs/studies/`.

## Request
`{"formula","adduct","mz":[..],"y":[..]}` or `"points":[[mz,y],..]`, plus any of: `mode` `unit` (default) | `hr`; `kind` `auto` (default) | `profile` | `centroid`; `scale` `fit` (default) | `mono`; numbers above zero `min_rel` 1, `tol_da` 0.5, `tol_ppm` 5, `margin` 1.5 (unit) or 0.5 (hr), `sigma_da` 0.2, `sigma_ppm` 3, `sigma_int` 0.1; in `hr` at most one width: `r200` (0, the default, = the whole fine structure), `width_da`, `width_ppm`.
`format` `json` (default) | `csv` answers the table below instead of the document; `label` (text) names the spectrum in that table.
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

## The table (`"format":"csv"`, `isofit_csv.rs`)
- Same request, same numbers and rounding as `iso-fit/1`, as text: header `stick,mz_theoretical,mz_observed,delta_mz_da,delta_mz_ppm,rel_theoretical_pct,rel_observed_pct,delta_rel_points,found`, one row per stick (`M`, `M+1`, ...; `found` `yes` | `no`, empty cells without a peak), one `unexplained` row per unexplained peak, a blank line,
  then `name,value` rows (text values always in quotes: `formula`, `adduct`, `mode`, `scale`, `scale_factor`, `score`, `score_mass`, `score_intensity`, `sticks_found`, `unexplained`, `spectrum` = `label`) and the citation line. Decimal point, `\n` line ends, no BOM.
- CLI: `ion fit SPEC.json --set 'formula=F,adduct=A,format=csv,label=sample 6.5 min' > table.csv` (stdout is the table, warnings stay on stderr). Site and app: the same bytes from `iso_fit` / rpc `isofit` (parity test above).
- Page (`mzlab/web/iso-table.js`, loaded on first use; `ISOTAB`): "Isotope comparison table" of the right-click menu (`spec.isoTable`, only with a pattern drawn) opens a small window in the panel with the rows of `p._isoFit` (m/z with 2 decimals and Δ in Da at unit resolution, 4 decimals and ppm at high resolution; one table per adduct of the form).
  A click or Enter on a row zooms on that stick (±1.5 Da, ±0.1 Da at high resolution; one undo step). "Download CSV", also "Isotope comparison (CSV)" in the panel's download menu (`spec.isoCsv`), asks the engine for the table of the request drawn with `label` = file · retention time and saves `<panel>_isotopes.csv` (a BOM is added for spreadsheets).
  Esc closes the table before the pattern (`ESC` entry `isotab`, priority 26); it follows the scan and closes when the pattern goes.
- Test: `tests_e2e/e2e_iso_table.py`.

## The overlay on the spectrum panel (`mzlab/web/iso-overlay.js`, loaded on first use; `ISOOVER`)
- `p.iso` = `{formula, ad}` (plus the fields of the Bench form: `adds`, `R`, `fw`, `def`, `style`, `pts`; `view` `overlay` | `mirror`; `scale` `fit` | `mono`; `mark` `bar` | `marker`). Set by the form (below) through `ISOOVER.set(p, iso)`: one undo step (`spec.isotopes`: pattern, zoom, intensity zoom) that zooms on `window` of the answer.
- `drawSpec` (`picchi.js`) asks `ISOOVER.fits(p, data[0], hrp)` before painting and calls `ISOOVER.draw(p, g, fits)` after the peak labels. One request per ion (one per adduct of the form); the points sent are the centroids the panel labels (`d.mz`, `kind` `centroid` when the scan also has a profile line), cut to the ion's window after the first answer; the last answer is kept on the panel (`p._isoFit`) and reused while the request text is the same.
  High resolution sends `mode` `hr`, `tol_ppm` of the file's profile and the width of the form or of the file (`r200`, `width_da`, `width_ppm`); unit resolution sends the defaults.
- Picture, the same at unit and high resolution: a hollow bar per stick at its own m/z (never moved onto the peak), height `rel_theo` × `scale.factor`; a label per stick of 1 % or more, "M+n theoretical % · observed % · Δ" (percentage points; plus the ppm at high resolution; "not found" without a peak), placed beside the bar where it touches no other label (the m/z labels of the peaks included; `p._a.isoLbls`); a quiet ring on the baseline for each unexplained peak; the Gaussian line of the form's "profile" style at high resolution.
  Legend: formula, adduct, width, score, sticks found, mass difference of M (Da or ppm), scale used; the colour is the theme token `--iso`.
- It stays through zoom, pan, scan and file changes (recomputed on the spectrum drawn). It goes with "Remove isotope pattern", with Esc when nothing more urgent is open (`ESC` entry `isotopi`, priority 60) and with undo. "Mirror isotope pattern" / "Overlay isotope pattern" (`spec.isoView`) puts it under the axis.
- Still the old simulation of `hr.js` (`HR.isoPat`, `HR.drawIso`): a charge distribution (`p.iso.cd`: the engine has no adduct for those ions) and "Replace" (`p.iso.only`).
- Test: `tests_e2e/e2e_iso_overlay.py`.

## The form (`mzlab/web/iso-form.js`, loaded on first use; `ISOFORM`)
- One form, two doors: "Isotope pattern of formula…" of the right-click menu (`spec.iso`) opens it as a small modal window at the click (`ISOFORM.open(p, e)`, `#isodlg`: the formula field has the focus, Enter draws, Esc closes); "Formulas → Isotope simulation" of the Bench shows it in the drawer (`ISOFORM.render(b, sp, done, "hri-")`: the controls keep their `#hri-*` ids, "More" is open). The Bench tab and its palette command (`cmd.iso`) are high resolution only; at unit resolution the door is the menu.
- Fields (`data-k`): `f` formula, "formula [adduct]", an ion with its charge (C10H14N+ = [M]+) or a name of the lists (suggestions of `ASKSUG`, `LISTENOMI`); adduct rows with shares (default adduct: `defAdduct` of the file, shown); `view` overlay | mirror; under "More": more adducts, and at high resolution only the style (sticks | profile), the peak width (resolving power, Da, ppm; FWHM, 10 %, 5 %) and the charge distribution. Buttons: Overlay, New cell, Replace (high resolution), Remove. Errors are written inside the form (`msg`): the page notices are under a modal window.
- The form opens on the pattern drawn, or on the last one of the panel (`p.isoLast`, saved with the session). The menu has no "Isotope pattern resolution…" any more (a field of the form).
- Test: `tests_e2e/e2e_iso_form.py`, `e2e_ask_contaminante.py` (names), `e2e_hr_isotopi.py` (drawer).

## Not done here
- The spectrum of a raw file in the same call (`ion fit FILE --rt A,B`): today `spectrum get FILE --rt A,B | ion fit - --set ...`.
- Several adducts in one answer (the Bench form): one request per ion. A charge distribution (ions of charge above the named adducts): no request can name them yet.
- A saturated detector is not detected (the points carry no flag for it).
- The table as `.xlsx` and a figure of the comparison from the CLI (`--figure`): CSV only for now.
- `--dry-run`: the function reads no file and runs in microseconds; a bad request is refused with its key before any work.
