Read docs/coda/BRIEF.md.

# DOCS-HR-VIEWS: Pages for the high-resolution views reachable in the interface (blank, PCA, PFAS, MSn tree)

**Goal.** Document the high-resolution analysis views that a user can reach today in the site and the app without developer switches: blank subtraction, PCA, PFAS view (`m/C`, `MD/C`), MSn tree, data-dependent MS2 list, spectrum comparison. First find which ones are reachable with Flow hidden (`tpmine-loader.js`, `riferimento.js`, `STAT.add`, `barra.js`): document only those, and list the others in the PR body.

**Read first.** `docs/agenti/manual.md`; the area files named by `docs/agenti/INDICE.md` for each view; `mzlab/web/lang/en/` texts of each view.

**Done means.** (1) One page or section per reachable view, in the words of the interface, under "High resolution" in `SUMMARY.md`, with a line in `index.md`. (2) Pictures from `tools/manual_shots.py` with the example files where a view works on them. (3) `python3 tools/build_manual.py --check` passes.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Flow (mzFlow) pages while it is hidden; anything not named in the goal.
