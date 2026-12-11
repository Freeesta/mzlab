Read docs/coda/BRIEF.md.

# LIB-ALL-DOCK: Identify-all table: overlay or docked beside the chromatogram

**Goal.** Owner's choice (11 Dec 2026): the «Identify all the MS2 of the file» table opens as today, a window over the page, and one click docks it as a panel beside the chromatogram, where it stays while the user works; one click brings it back. Docked, a row click (or ↑/↓) moves the chromatogram cursor to the row's RT and the MS2 panel to its scan (`gotoScan`), and the hovered row marks its peak on the chromatogram.

**Why.** Reviewing hundreds of rows needs the chromatogram in view; a mini-TIC inside the window would duplicate it.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/libreria-finestra.js` (`identifyAll`: the «Identify all the MS2 of the file» window, columns aligned with the library tab on 11 Dec 2026), the layout docs (`grep -n layout docs/agenti/INDICE.md`), `mzlab/web/layout.js` (rows and quotas only).

**Done means.** 1. Same in site and app. 2. The dock state is remembered like the other panels. 3. Keyboard: ↑/↓ moves the selection and the cursor. 4. e2e: dock, select, undock.

**Out of scope.** Changing the levels.

**Follow-ups.** Closing step of the brief.
