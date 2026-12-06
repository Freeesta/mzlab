Read docs/coda/BRIEF.md.

# PROPOSAL-PICTURE-PLAIN: the assistant's proposals drawn without brackets

**Goal.** A proposal of «Propose structures» (`TP_Mine/lazy/struct-ai.js`) is drawn with `TPMOL.svg(smiles, { mode: "structure", delta: "" })`, which falls back to the bracket notation: the whole structure inside square brackets with an empty change, and the picture's accessible name reads «Parent with : site». A proposal is a whole structure: draw it with the mode `plain` of `TP_Mine/js/46_tp_mol.js` (added by ACCEPTED-STRUCTURE-SLOT for the accepted structure) and name the picture after the proposal («Proposal N: name»).

**Why.** Brackets mean «a change somewhere in this zone» (`docs/agenti/drawing.md`); around a full proposed structure they say the wrong thing.

**Read first.** `docs/agenti/llm-structures.md`, `TP_Mine/js/46_tp_mol.js` (`svg`, `describe`), `tests_e2e/e2e_struct_ai.py`.

**Done means.** 1. The picture of a proposal has no bracket and its accessible name is the proposal's. 2. `tests_e2e/e2e_struct_ai.py` checks both. 3. `docs/agenti/llm-structures.md` names the mode.

**Out of scope.** The drawings of `interp/1` (their brackets are right); the engine.

**Follow-ups.** Closing step of the brief.
