Read docs/coda/BRIEF.md.

# SPEC-AMPLIFY

**Goal.** Magnify the intensity of one stretch of a spectrum or chromatogram (for example m/z 300-600 × 10) so that small peaks become readable, with the factor written over the stretch, as the "Amplify" of the Xcalibur Qual Browser Display menu.

**Why.** Xcalibur comparison study of 9 Dec 2026 (`docs/studies/XCALIBUR_COMPARISON.md`): mzLab has log scale, relative intensity and lock y, but no way to show a weak region next to a strong base peak in the same figure. It matters for MS2 spectra and figures for papers.

**Read first.** `grep -n 'chart\|panel' docs/agenti/INDICE.md` and the chart area file; the panel menu (`ctx.panel.*` keys in `mzlab/web/lang/en/ctx.js`) and its Display options (`cmd.disp`).

**Scope.**
- Display only: no number changes. Panel right click "Amplify region…": drag the x stretch, pick the factor (2, 5, 10, 20, custom); a label "×10" over the stretch; several stretches allowed; "Remove amplification".
- Kept in the session and in the exported PNG/SVG; the CSV/Excel data stay unamplified and the export notes the factor.
- Interface only (JS), so no engine or CLI route: say so in the PR body. If the figure command of the CLI draws panels, add the same option there with a parity test of the image bytes.
- Keyboard and screen reader access like the other panel actions; e2e test with a screenshot.

**Done means.** A synthetic spectrum shows the amplified stretch with its label, the exported PNG has it, the data export is unchanged; `python3 tools/pre_pr.py` green.

**Out of scope.** Other Display menu items.

**Follow-ups.** Closing step of the brief.
