Read docs/coda/BRIEF.md.

# LIB-ALL-GROUP: Group the identify-all rows by compound

**Goal.** A toggle that folds the rows of the same compound (first InChIKey block) across RT into one row: RT range, best score, count, expandable. Repeated rows are often tailing, carry-over or a split peak.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/libreria-finestra.js` (`identifyAll`: the «Identify all the MS2 of the file» window, columns aligned with the library tab on 11 Dec 2026), `mzlab/web/ident-pannello.js` (`groupsOf`).

**Done means.** 1. Grouping by the engine once LIB-PANEL-ENGINE gives `libmatch/1` compounds. 2. Excel keeps one row per peak. 3. e2e.

**Out of scope.** Changing the levels.

**Follow-ups.** Closing step of the brief.
