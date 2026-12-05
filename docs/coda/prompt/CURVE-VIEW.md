Read docs/coda/BRIEF.md.

# CURVE-VIEW: The calibration plot of `quant.curve`

**Goal.** A Flow view of the `calibration/1` document of `quant.curve`: per compound the standards against concentration, the fitted line with its weights, the residuals, LOD/LOQ, the excluded standards drawn apart with their reason on hover, and the standards table with accuracy.

**Why.** `quant.curve` prints the numbers; the owner judges a curve by looking at it (calibration.md, "Not yet"). `quant.kinetics` got its view in KINETICS-VIEW: reuse its pattern.

**Read first.** `docs/agenti/calibration.md`, `flow/lazy/flow-views-kinetics.js` (the decay view: chart, marks, data table, the hand-off from `flow-report.js`, the OPFS button on the node), `tests_e2e/e2e_flow_kinetics_view.py`.

**Done means.** 1. The view reads only the document (the line comes from its slope and intercept; anything more goes into the Rust text with a parity test). 2. Excluded and absent standards are visible, never dropped silently. 3. An e2e test on a committed `calibration/1` of the curve tests. Click exclusions (writing `exclude`) are a later step, out of scope.

**Out of scope.** New fit models; click exclusions.

**Follow-ups.** Closing step of the brief.
