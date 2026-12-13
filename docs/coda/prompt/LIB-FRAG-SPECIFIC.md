Read docs/coda/BRIEF.md.

# LIB-FRAG-SPECIFIC: How specific each matched fragment is, on the mirror

**Goal.** Weight the matched peaks of the mirror by how common their m/z is in the loaded libraries (a document frequency read from the Flash fragment index, no new index): ubiquitous fragments drawn thinner, rare ones marked. A short «specific peaks n» next to the scores, the method in the tooltip.

**Why.** It tells whether a high entropy rests on two banal ions or on diagnostic fragments (owner's collected opinion, 11 Dec 2026).

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `crates/mzlab-lib/src/flash.rs`, `docs/agenti/libraries.md`.

**Done means.** 1. The frequency comes from the engine (wasm and CLI give the same numbers; parity test on a synthetic library). 2. Colours from CSS variables, colour-blind safe, data table of the mirror lists the weight. 3. e2e.

**Out of scope.** Changing the ranking score.

**Follow-ups.** Closing step of the brief.
