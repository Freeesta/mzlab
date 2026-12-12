Read docs/coda/BRIEF.md.

# DOCS-SHOTS-ALL: every missing scripted screenshot of the user docs

**Goal.** One chat, one PR, 3 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/DOCS-SHOTS-ALL.md`; read it first.

1. **DOCS-SHOTS-MORE**: Every page of the user documentation that describes a view has a picture of it. Today `tools/manual_shots.py` makes the start page, Full Scan overview, chromatogram, spectrum, XIC, MRM, high-resolution spectrum, map, periodic table and search. Add, with the example files of `mzlab/web/esempi/` only: integrated XIC peak with the table of areas (`data/integration.md`), isotope pattern over a spectrum (`hr/formulas.md`), the Draw view with one structure and its formula (`tools/draw.md`), the contaminant panel (`tools/contaminants.md`), the calculator with adducts (`tools/calculator.md`), the scan list (`data/method.md`).
2. **DOCS-HR-VIEWS-SHOTS**: Add screenshots of the feature table, blank subtraction, PCA, Kendrick, PFAS and spectrum comparison to `hr/series.md` and `hr/ms2.md` through `tools/manual_shots.py`, with the example files of `mzlab/web/esempi/`.
3. **DOCS-DRAW-SHOTS**: Screenshots of the check, CIP, substructure search, evidence, bond cut and mechanism cards for the three Draw pages, through `tools/manual_shots.py` with the synthetic structures.

**Read first.** `docs/coda/parti/DOCS-SHOTS-ALL.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: DOCS-SHOTS-ALL`.
