Read docs/coda/BRIEF.md.

# ACCEPTED-STRUCTURE-SLOT: the accepted structure in the Slots tab, removable, and from Draw

**Goal.** The Structure slot of the Slots tab (`TP_Mine/js/48_tp_slots.js`) shows the structure the chemist accepted for the row (`TPDEC.structure`: picture by `TPMOL.svg`, name, SMILES, origin), with a «Remove» button (`TPDEC.setStructure(series, key, null)`, logged as the user's), and Draw can keep its drawing as the row's structure (`from: "user"`; one already there is replaced only by an explicit second click, as «Propose structures» does).

**Why.** Follow-up of CARD-ACCEPTED-STRUCTURE: the accepted structure is on the card and in the exports, but the page shows it only while the proposals panel is open, nothing removes it, and only «Propose structures» writes one.

**Read first.** `docs/agenti/llm-structures.md` (the accepted structure), `TP_Mine/js/45_tabui_decisioni.js`, `TP_Mine/lazy/struct-ai.js`, `tests_e2e/e2e_tabui_slots.py`.

**Already on main (re-check before coding).** `TPDEC.structure` / `setStructure` and its `tpdec` event; `feature-decisions/1` `accepted` on the card; the export columns.

**Done means.** 1. The slot shows the accepted structure without the assistant switched on, and follows the `tpdec` event. 2. Remove and the Draw route are the user's actions in the operation log; the level and the note are never touched. 3. Browser test (keyboard, 390 px, axe). 4. Agent docs.

**Out of scope.** New engine routes; the bytes of the card and of the exports.

**Follow-ups.** Closing step of the brief.
