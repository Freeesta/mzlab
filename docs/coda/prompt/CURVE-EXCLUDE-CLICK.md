Read docs/coda/BRIEF.md.

# CURVE-EXCLUDE-CLICK: Exclude a standard from the calibration view

**Goal.** In the calibration view of `quant.curve` (`flow/lazy/flow-views-curve.js`), clicking a standard (or its row in the standards table) asks for a reason and adds `analyte|sample|reason` to the step's `exclude` parameter in the plan; clicking an excluded standard offers to restore it. The plan changes, the run is the usual one: the view never refits in JS.

**Why.** The owner judges a curve by looking at it (calibration.md); today an exclusion means typing the `exclude` text by hand. Excluding stays a user choice with a written reason, never automatic.

**Read first.** `docs/agenti/calibration.md` (Parameters, View), `flow/lazy/flow-views-curve.js`, how other views write a step parameter into the plan, `tests_e2e/e2e_flow_curve_view.py`.

**Done means.** 1. The click writes only the `exclude` parameter (same text as by hand; the reason is required). 2. Restoring removes exactly that entry. 3. The link from the integrations table to the curve of an analyte, if cheap; else a follow-up row. 4. e2e test on the committed `calibration/1` and a plan with one `quant.curve` step.

**Out of scope.** Automatic outlier exclusion; new fit models.

**Follow-ups.** Closing step of the brief.
