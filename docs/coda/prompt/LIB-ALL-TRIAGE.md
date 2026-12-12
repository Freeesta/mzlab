Read docs/coda/BRIEF.md.

# LIB-ALL-TRIAGE: Filter, search and triage in the identify-all table

**Goal.** A compact bar over the table: free search (name, formula, m/z, InChIKey) and quick filters (entropy ≥, peaks ≥, library, hide unnamed records); on the selected row, keys A (accept), X (reject), S (to review) with counters in the header and «export accepted only». The decisions go where LIB-ASSIGN saves an assignment.

**Why.** Hundreds of rows are reviewed one by one today.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/libreria-finestra.js` (`identifyAll`: the «Identify all the MS2 of the file» window, columns aligned with the library tab on 11 Dec 2026).

**Done means.** 1. Filters in the tooltip-first style (short labels). 2. Decisions saved and exported, never applied by themselves. 3. e2e.

**Out of scope.** Changing the levels.

**Follow-ups.** Closing step of the brief.
