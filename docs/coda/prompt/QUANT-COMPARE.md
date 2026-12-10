Read docs/coda/BRIEF.md.

# QUANT-COMPARE: mzLab MRM areas and curves against Skyline and the instrument software

**Goal.** `quant_compare.py` (new, in a `valida` folder of `tools/`) reads an mzLab quantitation export and a reference export (a Skyline report CSV from a Panorama Public document, or a MultiQuant/Analyst results table), matches peaks by sample and transition, and writes: area ratio per peak, median and 95% range of the relative difference, a Bland-Altman table, the calibration curve of both, back-calculated standard concentrations with accuracy, and the peaks found by only one side.

**Why.** Stage 3 of `docs/studies/PUBLICATION_ROADMAP.md`. Criteria: median area difference under 5%, back-calculated standards within 15% (20% at the LLOQ, ICH M10), each large difference explained (peak bounds, smoothing, baseline).

**Read first.** `grep -n 'quant\|curve' docs/agenti/INDICE.md` and those area files; the `quant` commands in `docs/agenti/cli.md`; `tools/validate_feat.py`.

**Done means.** 1. Column names of the reference exports are aliases in one table, with a clear error naming the missing column. 2. Integration settings of both sides are written in the output. 3. Tests on synthetic exports with a known truth. 4. Figures (Bland-Altman, curves) are data only here; PAPER-FIGURES draws them. 5. Real results stay in `mzlab-dati`.

**Out of scope.** Changing mzLab's integration to match the reference; if the comparison shows a real error, open a follow-up row.

**Follow-ups.** Closing step of the brief.
