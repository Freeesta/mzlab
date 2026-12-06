Read docs/coda/BRIEF.md.

# DRAW-LOAD-UNSAVED: a drawing just loaded reads as «not saved»

**Goal.** `TPDraw.load(smiles)` marks the canvas saved (`Pulito.markSaved`, `mzlab/web/draw.js`), yet a second `TPDraw.load` right after it, with no edit in between, opens «Your drawing is not saved» (`confirmDiscard("load")`, `mzlab/web/disegno-pulito.js`). Find why the loaded canvas reads dirty (is the canvas still blank when `markSaved` reads it, so nothing is saved? does the layout or the zoom settle after it?) and make a load without an edit clean, so «Edit» on two proposals in a row, or «Open in Draw» twice, asks nothing. A canvas the user edited must still ask.

**Why.** Seen while testing ACCEPTED-STRUCTURE-SLOT in headless Chromium on the built site: `TPDraw.load('CCO')`, then `TPDraw.load('Oc1ccccc1')` waits on the question. Reproduce it in a browser test first; if it does not reproduce, say so in the PR and close the row.

**Read first.** `docs/agenti/drawing-unsaved.md`, `mzlab/web/disegno-pulito.js`, `TPDraw.load` in `mzlab/web/draw.js`, `tests_e2e/e2e_disegno_pulito.py`.

**Done means.** 1. A browser test: load, load again, no question; load, edit, load, the question. 2. `drawing-unsaved.md` says what a load means for the unsaved state.

**Out of scope.** The wording of the dialog; the desktop window's close question.

**Follow-ups.** Closing step of the brief.
