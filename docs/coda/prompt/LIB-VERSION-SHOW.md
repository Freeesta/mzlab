Read docs/coda/BRIEF.md.

# LIB-VERSION-SHOW: Version and date of each library in the library tab

**Goal.** The tooltip of each library switch shows source, version and date of the index (`.idx.json`: size, date, SHA-256; catalog `versione`), and the search result records them, so an annotation can be reproduced.

**Why.** Reproducibility of reported annotations.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`. `mzlab/web/libreria-cartella.js`, `docs/agenti/libraries.md` (`SEC_LIBINFO`).

**Done means.** 1. Version and SHA-256 in the tooltip and in the saved/exported result. 2. Same fields from the CLI route. 3. e2e.

**Out of scope.** Re-indexing libraries.

**Follow-ups.** Closing step of the brief.
