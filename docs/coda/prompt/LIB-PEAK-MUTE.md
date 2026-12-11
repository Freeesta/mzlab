Read docs/coda/BRIEF.md.

# LIB-PEAK-MUTE: Mute a query peak and see the scores again

**Goal.** A click on a peak of the spectrum side of the mirror mutes it (co-isolated ion, residual precursor); the search runs again without it and the table shows the new scores and order, with the muted peaks listed and one click to restore them. The muted list is logged with the result.

**Why.** The quickest test of how robust an annotation is.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria.js` (`mirror`, `_mg` for the peak under the pointer).

**Done means.** 1. Rescoring by the engine with the reduced query (same route as the normal search). 2. Keyboard access (peak list in the mirror's data table). 3. e2e: muting a shared peak lowers the score.

**Out of scope.** Saving muted peaks in the file.

**Follow-ups.** Closing step of the brief.
