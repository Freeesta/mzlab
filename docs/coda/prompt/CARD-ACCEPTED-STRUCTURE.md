Read docs/coda/BRIEF.md.

# CARD-ACCEPTED-STRUCTURE: the accepted structure on the card and in the exports

**Goal.** A structure the chemist accepted in «Propose structures» (`TPDEC.setStructure`: `{smiles, name, by: "user", from}`) reaches the feature card (`feature-decisions/1`, drawn by molkit `card_decisions` / `chem::card_draw::drawn`) and the table exports beside the decided level, in the site, the app and `mzlab-cli table card --decisions`, with the same bytes.

**Why.** Follow-up of AI-STRUCTURE-PANEL: the choice is stored in the browser per series and row, but `decisionsOf` in `TP_Mine/js/48_tp_slots.js` still sends only the `interp/1` drawing, so the card and the exports do not show it.

**Read first.** `docs/agenti/llm-structures.md`, `docs/agenti/actor.md`, `docs/agenti/mzfeat-table.md` (card, `feature-decisions/1`), `TP_Mine/js/45_tabui_decisioni.js`.

**Already on main (re-check before coding).** `TPDEC.structure` / `setStructure`; the card draws a `structure` `{smiles, drawing, by}` of `interp/1`.

**Done means.** 1. `feature-decisions/1` carries the accepted structure (a SMILES with `by: "user"` and its origin) when there is one; a card without it keeps its bytes. 2. Parity test site/app/CLI on a synthetic decisions file. 3. The level stays the chemist's, never written by the assistant. 4. Agent docs.

**Out of scope.** Sending the structure to a model again.

**Follow-ups.** Closing step of the brief.
