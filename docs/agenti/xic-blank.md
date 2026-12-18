# Samples and blank in an XIC panel (`xic-bianco.js`, #5715)

The button «Same window in every file, blank overlay and ratio» sits in the bar group Extract of an XIC panel (`azioni-barra.js`, row `xblk`). It opens a pop-up built by `xic-bianco.js` (lazy: `loadScript("m:xic-bianco.js")`, `XICBIANCO.pop`).

## What it does
- **Show in every file**: unhides the lines of every compatible file for every trace of the panel (`series.visibility`, one undo step). Files left out are listed with a reason: MRM data only, MS² or another tab, not the file chosen in the bar (follow mode), not ticked in the file list. `XICBIANCO.sort` decides.
- **Blank**: the select lists the files whose role is `blank` in the sample table (`SAMPLES_DOC.kindOf`). Choosing one shows its lines and hides the other blanks' lines; «None» hides all of them. Nothing is subtracted and no integration changes.
- **Ratio table**: one row per integrated window of a non-blank file on the panel: RT bounds, sample area, blank area, ratio. The numbers come from `QUALITA.blankRatio` (engine `mzlab_core::blank_ratio`, the bytes of `mzlab-cli peak area --blank`). Baseline of a record: `zero` and `line` as saved; `edges` (or a HR `base`) uses the line the engine finds on the sample, applied to the blank too, because the engine takes one baseline for the pair.
- A blank with no data, an unreadable one, one with area ≤ 0, no blank chosen, or a blank with no line in the panel: no ratio and the reason in the cell (`xblank.why.*`). The header tooltip says the ratio is a measure, not proof of identity.

## Traps
- The data of a hidden blank is not in `p._a.sr`; the table reads `seriesOf(p)`, which has every line.
- `p._blk` (the chosen blank) is not saved with the session; it is read back from `p.hid` when the pop-up opens.
- Test: `tests_e2e/e2e_xic_bianco.py` (needs the site with the engine).
