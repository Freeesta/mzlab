Read docs/coda/BRIEF.md.

# QUAN-CURVE-VIEW

**Goal.** A calibration view in the Data tab, like the Xcalibur Quan Browser: per compound the calibration curve (levels, fit, weighting, origin, R², residuals), the result table per sample (area, ISTD ratio, calculated amount, deviation) and the chromatogram of each sample with its integration, all linked.

**Why.** Xcalibur comparison study of 9 Dec 2026 (`docs/studies/XCALIBUR_COMPARISON.md`). Calibration curves exist only as Flow steps and in the CLI; Flow is hidden in the site by the owner's choice, so a site user integrates peaks and then builds the curve in Excel.

**Read first.** `grep -n 'quant\|curve\|peak table' docs/agenti/INDICE.md` and those area files; the curve step (`err.flow.curve.*` keys) and `quant targets`; the peak table and the sample table (sample type, level, amount).

**Scope.**
- Reuse the existing curve engine; no second fit code. The view reads the peak table plus the sample types and levels of the sample table.
- Site/app: "Calibration" panel: curve plot with points (excluded points greyed and kept), fit model and weighting chosen by the user and logged, table of results, click a point to open its chromatogram; Download Excel.
- CLI: the existing route, plus whatever key the view needs; parity test of the result table bytes.

**Done means.** On a synthetic series of five standards and three samples the view shows the same curve and amounts as the CLI; `python3 tools/pre_pr.py` green.

**Owner decision.** 9 Dec 2026: yes, the view goes in the Data tab while Flow stays hidden.

**Out of scope.** Showing Flow; regulatory audit trail.

**Follow-ups.** Closing step of the brief.
