Read docs/coda/BRIEF.md.

# ISO-MATCH-ENGINE: theoretical isotope pattern against a measured spectrum, stick by stick

**Goal.** One engine function compares the isotope pattern of a formula with a measured spectrum and answers the differences, at unit and at high resolution, the same bytes in site, app and CLI. Study: `docs/studies/ISOTOPE_OVERLAY_STUDY.md`.

**Why.** Today the comparison is JavaScript (`drawIsoUnit` in `mzlab/web/spettro.js`, `drawIso` in `mzlab/web/hr.js`: nearest peak, centroid, shift, scale) and it writes no difference; an agent has no route for it (`raw isotopes` covers M+1 and M+2 at nominal mass, from a file).

**Read first.** `crates/mzlab-core/src/ionpattern.rs`, `isofine.rs`, `isoscore.rs` (`fine_pattern`, `isotope_score`), `rawiso.rs` (shape of a route with choices and warnings), `mzlab/web/spettro.js` (`drawIsoUnit`), `mzlab/web/hr.js` (`mergeBy`, `fwhmFn`, `drawIso`), `docs/agenti/raw-access.md`, `docs/agenti/cli-agenti.md`, `docs/agenti/wasm-caps.md`.

**Scope.**
- New module in `mzlab-core` (files of at most 500 lines), route `api/iso_fit`, JSON `iso-fit/1`. Input: `mz[]`, `y[]` of one spectrum, `formula`, `adduct`, `mode` `unit|hr`, and for `hr` the resolving power at m/z 200 (0 = fine structure) or a width in Da or ppm; `--set` thresholds with printed defaults: `min_rel` 1 (%), `tol_da` 0.5 (unit), `tol_ppm` (hr, default from the caller), `scale` `fit|mono`.
- Theoretical sticks: `ionpattern` (unit) or `fine_pattern` merged at the width (hr; move the merge of `HR.mergeBy` to Rust, same numbers).
- Per stick: `mz_theo`, `rel_theo`, `found`, `mz_obs` (centroid of the observed peak for profile data, the stick itself for centroid data), `int_obs`, `rel_obs` on the scale chosen, `d_mz` (Da, and ppm in `hr`), `d_rel` (percentage points) and `d_rel_pct` (relative).
- `unexplained`: observed peaks inside the cluster window above `min_rel` that no stick takes.
- `scale` (the factor and how it was chosen), `window` (`mz0`, `mz1`: first to last stick ≥ `min_rel`, with the margin; `y_top`: the top of the cluster) so every interface zooms alike, `score` with its terms (reuse `isoscore`; unit: say which terms apply), `choices` and `warnings` (`warn.iso.fit.*`: no peak at M, saturated top, fewer than two sticks found).
- CLI `mzlab-cli ion fit FORMULA ADDUCT (--spectrum FILE.json | FILE --rt A,B [--ms-level N])`, `--json`, `--dry-run`, distinct exit codes pinned in a test, schema, catalogs, the task table of `for-agents.md`, `commands --find "isotope pattern fit spectrum"`.
- Site: a lazy `.wasm` with room or a new one (never `rotte`); app: native route. No interface change here (row `ISO-OVERLAY-ONE`).

**Tests.** Synthetic spectra with invented formulas: a CHNO ion, one with Cl2, one with Br, profile and centroid, unit and hr; a spectrum with M+2 raised by 30 % gives that `d_rel`; an interfering peak is `unexplained`; a missing M is a warning, not an error. Parity test site = app = CLI byte for byte (the wasm leg fails in CI when its tools are missing). `python3 tools/pre_pr.py` green.

**Done means.** The route answers the same JSON in the three places; the numbers of today's overlay (position, height of the circles) can be read from it; module sizes in the PR body.

**Out of scope.** Drawing, the form, the table (rows `ISO-OVERLAY-ONE`, `ISO-OVERLAY-FORM`, `ISO-MATCH-TABLE`); several adducts and charge distributions in one answer.

**Follow-ups.** Closing step of the brief.
