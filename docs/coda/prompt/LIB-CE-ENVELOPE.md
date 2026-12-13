Read docs/coda/BRIEF.md.

# LIB-CE-ENVELOPE: Collision-energy envelope for a grouped compound

**Goal.** A compound grouped from several spectra (×N badge) can draw on the library side of the mirror an envelope: per fragment the min–max relative intensity over the energies, with the energies listed in the data table. The CE of the query, when known, is in the header.

**Why.** It shows whether the match holds across energies or rests on one spectrum.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026).

**Done means.** 1. Envelope computed by the engine from the spectra of the group (wasm and CLI). 2. Semi-transparent band from CSS variables, data table. 3. e2e with a synthetic compound at three energies.

**Out of scope.** A CE slider (owner's evaluation 11 Dec 2026: the envelope is enough).

**Follow-ups.** Closing step of the brief.
