Read docs/coda/BRIEF.md.

# ISO-OVERLAY-MORE: the isotope overlay at unit resolution and from the periodic table

**Goal.** One chat, one PR, 3 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/ISO-OVERLAY-MORE.md`; read it first.

1. **ISO-OVERLAY-PROFILE-UNIT**: On profile scans the owner should also see the theoretical envelope. `isofit_peaks.rs` already walks the apexes: add to the answer the full width at half height it measures on the most intense paired peak (`kind.fwhm_da`, null on centroids; schema additive), then `iso-overlay.js` draws the Gaussian sum of the sticks at that width with `scale.factor` (unit resolution; high resolution keeps the width of the form). The page must then send the profile points (`d.pmz`/`d.py`) with `kind` `profile` instead of its centroids, and the labels must still match the m/z labels of the panel: measure both ways on the synthetic profile file (`P_FullMass`) and state the difference in the PR.
2. **ISO-FORM-LR-PALETTE**: `barra.js` lists the tool `iso` in the group `form` marked `hr: true`, so without a high-resolution file neither the toolbar entry nor the palette command exists; the isotope form (`mzlab/web/iso-form.js`, `ISOFORM.open(p, e)`) works at unit resolution and is reachable only from the right-click menu of a spectrum. Make `cmd.iso` available whenever a spectrum panel exists: at high resolution it keeps opening the Bench tab; otherwise it calls `ISOFORM.open` on the active spectrum (or the first one), centred. Do not show the other Bench tools at unit resolution. Tests: `e2e_iso_form.py` gains a step that runs the palette command on the synthetic `B_FullMass` file; the palette tests that count the commands at unit resolution are updated and listed.
3. **PT-PATTERN-ON-SPECTRUM**: The "Build a formula" row of the periodic table (`tavola-periodica.js`, `docs/agenti/periodic-table.md`) shows the isotope pattern of a formula in the dialog. Add one control that sends the same formula, ion and total m/z to the pattern drawn over the active spectrum panel (`spec.isotopes`, `isoAsk` in `spettro.js`, `drawIsoUnit`; high resolution: `hr.js`), so the simulated sticks can be compared with the observed ones. The spectrum overlay must accept the total m/z (`mass` of `api/ion_pattern`) at unit resolution; say in the PR what high resolution does with it.

**Read first.** `docs/coda/parti/ISO-OVERLAY-MORE.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: ISO-OVERLAY-MORE`.
