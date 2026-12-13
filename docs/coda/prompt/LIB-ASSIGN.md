Read docs/coda/BRIEF.md.

# LIB-ASSIGN: Assign a candidate and its confidence level from the library tab

**Goal.** In the «Libraries» tab a click on a candidate only shows the mirror. Add an «Assign» action on the chosen candidate that records the analyst's decision: compound, InChIKey, formula, library and accession, scores, and the confidence level proposed by `LIVELLI.assess` (Schymanski; LR stays without level, Principle 1), editable by the user. A ✓ marks the assigned row. The same tab opens from a feature-table row (owner, 11 Dec 2026: one panel for a single peak and for the review of an extracted feature list), and the assignment lands in that row.

**Why.** Opinion collected by the owner (11 Dec 2026): the flow must end with a recorded decision, distinct from «I am looking at this candidate».

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`. `mzlab/web/libreria.js` (`assess`), `docs/agenti/mzrun.md`, the feature table docs (`grep -n feature docs/agenti/INDICE.md`).

**Done means.** 1. The assignment is saved where the session and the feature table keep annotations (find the existing field; no new format if one fits), with the decision logged. 2. Same in app and CLI (a `table` route that sets the annotation of a row, `--json`). 3. A small card under the mirror: 2D structure (the renderer of «What is it?»), InChIKey and SMILES with copy. 4. e2e with synthetic data.

**Needs.** The owner's choice if more than one place could hold the annotation.

**Out of scope.** Automatic assignment without the user.

**Follow-ups.** Closing step of the brief.
