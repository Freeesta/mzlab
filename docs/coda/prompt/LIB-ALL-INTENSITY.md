Read docs/coda/BRIEF.md.

# LIB-ALL-INTENSITY: MS1 intensity of the precursor in the identify-all table

**Goal.** A column with the MS1 intensity (or area) of each row's precursor, with a light bar behind the number, sortable, so a dominant peak stands out from background.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/libreria-finestra.js` (`identifyAll`: the «Identify all the MS2 of the file» window, columns aligned with the library tab on 11 Dec 2026), the XIC routes (`grep -n xic docs/agenti/INDICE.md`).

**Done means.** 1. Values from the engine (one batched route, CLI parity), not computed in JS. 2. Column in the Excel export. 3. e2e on synthetic data.

**Out of scope.** Changing the levels.

**Follow-ups.** Closing step of the brief.
