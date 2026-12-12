Read docs/coda/BRIEF.md.

# LIB-TREND-SPARK: Trend of the peak across samples in the library tab

**Goal.** When several files are open (series, kinetics, blank vs sample), a tiny curve of the peak's area across them next to the spectrum line of the «Libraries» tab; the values in its tooltip and data table.

**Why.** Seeing whether the peak only appears in treated samples orients the search (exact, analogs, discard).

**Reuse.** Feature trends and kinetics (`grep -n kinetic docs/agenti/INDICE.md`), the feature table row the tab is opened from (LIB-ASSIGN).

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026).

**Done means.** 1. Areas from the existing engine route (no JS integration). 2. Colours from CSS variables, data table. 3. e2e with three synthetic files.

**Out of scope.** Statistics on the trend.

**Follow-ups.** Closing step of the brief.
