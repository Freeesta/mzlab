Read docs/coda/BRIEF.md.

# PAPER-FIGURES: One command rebuilds the paper's figures from CLI output

**Goal.** `tools/figure/paper_a.py --data DIR --out DIR` draws the figures and supplementary tables of the first paper from `mzlab-cli --json` outputs and the reports of WIFF-PWIZ-REPORT and QUANT-COMPARE: reader agreement per file, Bland-Altman of areas, calibration curves, an MRM chromatogram site vs app vs CLI, and a run-time table.

**Why.** Stage 5 of `docs/studies/PUBLICATION_ROADMAP.md`: reviewers and readers must be able to rebuild every figure.

**Read first.** the owner's skill for figures in reports (`report-e-manoscritti`, if available in the session), `docs/agenti/figure*.md` via `docs/agenti/INDICE.md`, the report formats of WIFF-PWIZ-REPORT and QUANT-COMPARE.

**Done means.** 1. Matplotlib only, vector output (PDF and SVG) plus PNG at 300 dpi; fixed fonts and sizes for a two-column journal. 2. Same input, same files. 3. A test draws every figure from synthetic inputs. 4. Real inputs come from `mzlab-dati` through `tools/dati_percorsi.py`; nothing real in the public repo.

**Out of scope.** Choosing the case study (owner and supervisor).

**Follow-ups.** Closing step of the brief.
