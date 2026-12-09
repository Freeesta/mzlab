Read docs/coda/BRIEF.md.

# PT-PATTERN-ON-SPECTRUM: From the periodic table to the pattern on the spectrum

**Goal.** The "Build a formula" row of the periodic table (`tavola-periodica.js`, `docs/agenti/periodic-table.md`) shows the isotope pattern of a formula in the dialog. Add one control that sends the same formula, ion and total m/z to the pattern drawn over the active spectrum panel (`spec.isotopes`, `isoAsk` in `spettro.js`, `drawIsoUnit`; high resolution: `hr.js`), so the simulated sticks can be compared with the observed ones. The spectrum overlay must accept the total m/z (`mass` of `api/ion_pattern`) at unit resolution; say in the PR what high resolution does with it.

**Read first.** `docs/agenti/periodic-table.md`, `mzlab/web/tavola-periodica.js`, `mzlab/web/tables.js`, `mzlab/web/spettro.js` (`isoAsk`), `mzlab/web/picchi.js` (`isoSim`), `.claude/rules/frontend.md`.

**Done means.** (1) With a spectrum open, the control closes the dialog, draws the pattern and zooms on it, as «Isotopic pattern…» does; without a spectrum it is disabled with a tooltip. (2) Undo works (`COMMANDS.run`). (3) An e2e test on a synthetic file; the tour stays valid; axe passes.

**Out of scope.** Searching the file for peaks with a pattern (a separate, larger idea: the owner decides).

**Follow-ups.** Closing step of the brief.
