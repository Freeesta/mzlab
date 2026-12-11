# DOCS-SHOTS-ALL: parts

The full prompts of the rows merged into `DOCS-SHOTS-ALL` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/DOCS-SHOTS-ALL.md`.

## DOCS-SHOTS-MORE: Scripted screenshots for integration, isotopes, Draw, contaminants, MRM table

**Goal.** Every page of the user documentation that describes a view has a picture of it. Today `tools/manual_shots.py` makes the start page, Full Scan overview, chromatogram, spectrum, XIC, MRM, high-resolution spectrum, map, periodic table and search. Add, with the example files of `mzlab/web/esempi/` only: integrated XIC peak with the table of areas (`data/integration.md`), isotope pattern over a spectrum (`hr/formulas.md`), the Draw view with one structure and its formula (`tools/draw.md`), the contaminant panel (`tools/contaminants.md`), the calculator with adducts (`tools/calculator.md`), the scan list (`data/method.md`).

**Read first.** `docs/agenti/manual.md`; `tools/manual_shots.py`; the e2e helpers of `tests_e2e/lib.py` and `tests_e2e/lib_xic.py`; for Draw an e2e that opens Ketcher (`grep -l ketcher tests_e2e/`).

**Measures.** Each new function of `SHOTS` makes its picture from the built site (`python3 tools/prepara_sito.py`), 1400 px wide, scale 1; total size of `docs/manual/img/` stays under 3 MB (say the size in the PR body).

**Done means.** (1) The new pictures exist and are referenced by their pages with a caption. (2) `python3 tools/build_manual.py --check` and `tests/test_manual.py` pass. (3) Every picture, old and new, made again with the default theme of the day (Slate once it is the default). (4) Running `python3 tools/manual_shots.py` twice gives pictures that look the same (no timing-dependent state).

**Follow-ups.** Closing step of the brief.

**Out of scope.** Flow (mzFlow) pages while it is hidden; anything not named in the goal.

## DOCS-HR-VIEWS-SHOTS

**Goal.** Add screenshots of the feature table, blank subtraction, PCA, Kendrick, PFAS and spectrum comparison to `hr/series.md` and `hr/ms2.md` through `tools/manual_shots.py`, with the example files of `mzlab/web/esempi/`.

**Read first.** `tools/manual_shots.py`, `docs/manual/hr/series.md`, `docs/manual/hr/ms2.md`.

**Done means.** `build_manual.py --check` passes and every figure comes from the tool.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## DOCS-DRAW-SHOTS

**Goal.** Screenshots of the check, CIP, substructure search, evidence, bond cut and mechanism cards for the three Draw pages, through `tools/manual_shots.py` with the synthetic structures.

**Read first.** `tools/manual_shots.py`, the Draw manual pages.

**Done means.** `build_manual.py --check` passes and each figure comes from the tool.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
