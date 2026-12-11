Read docs/coda/BRIEF.md.

# ISO-OVERLAY-ONE: the theoretical pattern over the measured spectrum, zoomed on the cluster, with the differences

**Goal.** The pattern drawn on a spectrum panel (`p.iso`, undo step `spec.isotopes`) comes from `api/iso_fit` and shows the differences, the same way at unit resolution (triple quad) and at high resolution. The owner asked for it on 9 Dec 2026: well zoomed, laid over the measured one, made to show differences. Study: `docs/studies/ISOTOPE_OVERLAY_STUDY.md`.

**Read first.** `mzlab/web/spettro.js` (`isoAsk`, `drawIsoUnit`, `spec.iso*`), `mzlab/web/hr.js` (`drawIso`, `isoPat`, `isoCurve`), `mzlab/web/picchi.js` (`drawSpec`: `_isoKey`, `isoSim`), `mzlab/web/banco.js` (`tIso`, `apply`), `docs/agenti/high-resolution.md`, `docs/agenti/data-3200.md`, `.claude/rules/frontend.md`, the theme colours (`docs/agenti/` area of colours; no literal colour).

**Scope.**
- Drawing only: every number comes from `iso-fit/1` (positions, heights, differences, window, score). Remove the comparison code of `drawIsoUnit` and `drawIso` (nearest peak, centroid, shift, scale).
- Theoretical sticks at their own m/z, never moved onto the observed peak and never offset by pixels; drawn so that the measured stick under them stays visible (outlined bar or marker; choose one, show both in the PR screenshots). Profile scans: also the theoretical profile at the peak width of the scan (unit resolution: the width measured on the scan, logged).
- Label per stick ≥ 1 %: "M+n theoretical % · observed % · Δ" (percentage points); high resolution adds the ppm; a stick with no observed peak says so; unexplained observed peaks of the cluster get a quiet mark. Labels never overlap (reuse the peak-label placement).
- Legend: formula, adduct, scale used, score; a theme colour for the theoretical series, in every theme.
- Zoom when the pattern is set: `window` of the answer (m/z from M − 1.5 to the last stick ≥ 1 % + 1.5 at unit resolution, ± 0.5 at high resolution; intensity to the top of the cluster with the usual headroom). Double click still gives the whole spectrum.
- The overlay stays when the user zooms, pans, changes scan or file (it is recomputed on the new spectrum): delete the `_isoKey` rule. It goes with "Remove isotope pattern", with Esc when nothing else is open (`azioni-esc.js` priority list), and with undo.
- Option `p.iso.view` `overlay|mirror` (mirror: theoretical pointing down under the axis), default `overlay`, saved with the session; the control comes with `ISO-OVERLAY-FORM`, here it is reachable from the right-click menu.
- Sessions saved before (a `p.iso` without the new fields) open as before.

**Tests.** e2e on synthetic LR and HR files (profile and centroid): the zoom is the window of the answer; the labels hold the three numbers of the route; a zoom on M+2 keeps the overlay; Esc and undo remove it; mirror view; axe passes; the existing `e2e_hr_isotopi.py`, `e2e_pannelli2.py`, `e2e_menu_limpio.py` are updated, not skipped (list every changed test in the PR). Screenshots before and after, LR and HR, light and dark.

**Done means.** No comparison arithmetic left in JS for the overlay; the same picture rules in LR and HR; start-up weight guard green (`tests/test_peso_avvio.py`: new code in a lazy script).

**Out of scope.** The form (`ISO-OVERLAY-FORM`), the table and downloads (`ISO-MATCH-TABLE`), the periodic-table button (`PT-PATTERN-ON-SPECTRUM`).

**Follow-ups.** Closing step of the brief.
