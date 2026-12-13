Read docs/coda/BRIEF.md.

# LIB-FRAG-ATOMS: Link a matched peak to the atoms of the candidate structure

**Goal.** On the 2D card of the chosen candidate (LIB-ASSIGN), hovering a matched peak highlights the substructure that explains it (fragment formula from the existing candidate-fragment code, atoms from the Drawing engine), and in analog mode colours the conserved part vs the part around the shift.

**Why.** It localises where a transformation happened.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `docs/agenti/msn-graph.md` (fragment formulas, `msngraph/candidates.rs`), the Drawing docs (`grep -n Drawing docs/agenti/INDICE.md`).

**Done means.** 1. Fragment-to-atoms mapping in Rust with a CLI route. 2. A fragment with several explanations shows all, never one chosen silently. 3. e2e on a synthetic molecule.

**Out of scope.** In-silico fragmentation models.

**Follow-ups.** Closing step of the brief.
