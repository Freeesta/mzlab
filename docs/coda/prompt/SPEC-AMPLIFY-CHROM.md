Read docs/coda/BRIEF.md.

# SPEC-AMPLIFY-CHROM: amplify a stretch of a chromatogram

**Goal.** SPEC-AMPLIFY added «Amplify region…» to spectrum panels (`mzlab/web/amplifica.js`, `p.amp = [{a, b, k}]`, command `spec.amplify`). Xcalibur's Amplify also works on chromatograms: a late small peak next to a big early one. Give chromatogram, XIC and MRM panels the same entry, the same factor menu, the same drag (an RT stretch instead of m/z) and the same «×N» bracket.

**Where.** `grafici.js` draws the traces through `U(s, v)` and `DC.rawLine` / `DC.polyline`: scale the drawn y inside the stretch only (copy of `s.ys`, the measured `s.y` untouched), never in the stacked or cascade views unless it reads well there (say what you chose). Register the actions for views `chrom`, `xic`, `mrm` in `amplifica.js`; the drag on a trace is a selection today (`eventi.js` mouseup: `p.sel`), so a waiting factor takes that drag. Integrations, areas, S/N and the data export stay as measured; the info sheet and PNG description name the stretch (`AMPLI.text`, already in `plotMeta` and `plotSheets`).

**Read first.** `docs/agenti/actions.md` (Amplify region), `mzlab/web/amplifica.js`, `mzlab/web/grafici.js` (the trace loop), `tests_e2e/e2e_amplifica.py`.

**Done means.** `e2e_amplifica` extended with a synthetic XIC: the stretch is drawn taller, areas and the data sheet unchanged, one undo step; before/after screenshots in the PR. `python3 tools/pre_pr.py` green. Interface only: say so in the PR body.

**Out of scope.** Other Display menu items.

**Follow-ups.** Closing step of the brief.
