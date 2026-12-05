Read docs/coda/BRIEF.md.

# CURVE-LINK-INTEGRATIONS: From the integrations table to the curve of an analyte

**Goal.** A row of the integrations table that feeds a `quant.curve` step (the table on its `responses` port) offers a link that opens the calibration view (`flow/lazy/flow-views-curve.js`, `F.openCurve`) on the `calibration/1` of that run, scrolled to the panel of the row's analyte (`[data-cal=panel][data-analyte=...]`).

**Why.** The owner judges a curve while looking at the integrations; today the curve is reached only from the step's node. Left over from CURVE-EXCLUDE-CLICK, where the link was not cheap: the table view does not know the downstream step or its kept document.

**Read first.** `docs/agenti/calibration.md` (View), `flow/lazy/flow-views-curve.js` (`curveStep`, the OPFS block), how `flow-views-features.js` finds the step fed by the step that made an item (`runLinks`), `tests_e2e/e2e_flow_curve_view.py`.

**Done means.** 1. The link appears only when the run has a `quant.curve` step fed by that table and its document (result or OPFS copy). 2. It opens the view on that analyte's panel, focused. 3. No link and no error otherwise. 4. e2e test on the committed `calibration/1`.

**Out of scope.** Changing the curve or the table data.

**Follow-ups.** Closing step of the brief.
