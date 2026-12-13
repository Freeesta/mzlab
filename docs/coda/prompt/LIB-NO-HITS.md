Read docs/coda/BRIEF.md.

# LIB-NO-HITS: Next steps when the library tab finds nothing

**Goal.** «No candidates» is a dead end. Offer one-click next steps: Analog search (after LIB-ANALOG-MODE), the precursor tolerance doubled for one search (logged), and other adducts ([M+Na]+, [M+NH4]+, [M−H]−...) from the adduct table of the engine.

**Why.** Opinion collected by the owner (11 Dec 2026).

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`.

**Done means.** 1. Each step states its parameter in the button tooltip and in the log. 2. The user decides; nothing runs by itself. 3. e2e with a synthetic library that only matches as [M+Na]+.

**Out of scope.** Running steps by themselves.

**Follow-ups.** Closing step of the brief.
