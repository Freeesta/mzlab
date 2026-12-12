Read docs/coda/BRIEF.md.

# LIB-MSN-PANEL: MSn libraries in the library tab

**Goal.** MSn libraries (MSnLib, `msn-lib/1`) appear in the «Libraries» tab but are off by default and searched only by the Flow `tree` algorithm. When the file has MS3+ for the precursor, let the tab search the tree and show the depth of the match (MS2 / MS3) with a selector of the child nodes.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`. `docs/agenti/msn-graph.md`, `docs/agenti/msnlib.md`, `crates/mzlab-core/src/msngraph/search.rs`.

**Done means.** 1. Tree search through the existing engine, CLI parity. 2. Depth shown in a short badge. 3. e2e on a synthetic MSn file.

**Out of scope.** New MSn scores.

**Follow-ups.** Closing step of the brief.
