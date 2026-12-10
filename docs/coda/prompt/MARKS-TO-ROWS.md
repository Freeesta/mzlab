Read docs/coda/BRIEF.md.

# MARKS-TO-ROWS: Hand-marked map points become table rows

**Goal.** The user decides: a spot the detection missed, or one the user wants regardless of thresholds, is marked by hand on the map ("mark"). Turn the marked points into rows with an area in every file.

**Read first.** `docs/agenti/data-map.md` (Marked points, `mappa-tabella.js`), `docs/agenti/quant-targets.md` (`quant.targets`, `quant union`, `features.union` with `origin`).

**Done means.** (1) A command of the marked-points table writes the points as a target list and runs the existing `quant.targets` executor on the files of the group. (2) The rows join the feature table of the page through the existing union with origin `marked`, never replacing a detected row. (3) The panel names the equivalent CLI call. (4) No new engine code unless a gap is found; then with parity. (5) e2e test on synthetic data.

**Out of scope.** Changing the snap rule of the marks.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
