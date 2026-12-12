# ISO-OVERLAY-MORE: parts

The full prompts of the rows merged into `ISO-OVERLAY-MORE` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/ISO-OVERLAY-MORE.md`.

## ISO-OVERLAY-PROFILE-UNIT

**Goal.** On profile scans the owner should also see the theoretical envelope. `isofit_peaks.rs` already walks the apexes: add to the answer the full width at half height it measures on the most intense paired peak (`kind.fwhm_da`, null on centroids; schema additive), then `iso-overlay.js` draws the Gaussian sum of the sticks at that width with `scale.factor` (unit resolution; high resolution keeps the width of the form). The page must then send the profile points (`d.pmz`/`d.py`) with `kind` `profile` instead of its centroids, and the labels must still match the m/z labels of the panel: measure both ways on the synthetic profile file (`P_FullMass`) and state the difference in the PR.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** `e2e_iso_overlay.py` has a profile-line step and the legend logs the width used.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## ISO-FORM-LR-PALETTE

**Goal.** `barra.js` lists the tool `iso` in the group `form` marked `hr: true`, so without a high-resolution file neither the toolbar entry nor the palette command exists; the isotope form (`mzlab/web/iso-form.js`, `ISOFORM.open(p, e)`) works at unit resolution and is reachable only from the right-click menu of a spectrum. Make `cmd.iso` available whenever a spectrum panel exists: at high resolution it keeps opening the Bench tab; otherwise it calls `ISOFORM.open` on the active spectrum (or the first one), centred. Do not show the other Bench tools at unit resolution. Tests: `e2e_iso_form.py` gains a step that runs the palette command on the synthetic `B_FullMass` file; the palette tests that count the commands at unit resolution are updated and listed.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The command is in the palette with an LR file open and the start-up weight guard is green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## PT-PATTERN-ON-SPECTRUM: From the periodic table to the pattern on the spectrum

**Goal.** The "Build a formula" row of the periodic table (`tavola-periodica.js`, `docs/agenti/periodic-table.md`) shows the isotope pattern of a formula in the dialog. Add one control that sends the same formula, ion and total m/z to the pattern drawn over the active spectrum panel (`spec.isotopes`, `isoAsk` in `spettro.js`, `drawIsoUnit`; high resolution: `hr.js`), so the simulated sticks can be compared with the observed ones. The spectrum overlay must accept the total m/z (`mass` of `api/ion_pattern`) at unit resolution; say in the PR what high resolution does with it.

**Read first.** `docs/agenti/periodic-table.md`, `mzlab/web/tavola-periodica.js`, `mzlab/web/tables.js`, `mzlab/web/spettro.js` (`isoAsk`), `mzlab/web/picchi.js` (`isoSim`), `.claude/rules/frontend.md`.

**Done means.** (1) With a spectrum open, the control closes the dialog, draws the pattern and zooms on it, as «Isotopic pattern…» does; without a spectrum it is disabled with a tooltip. (2) Undo works (`COMMANDS.run`). (3) An e2e test on a synthetic file; the tour stays valid; axe passes.

**Out of scope.** Searching the file for peaks with a pattern (a separate, larger idea: the owner decides).

**Follow-ups.** Closing step of the brief.
