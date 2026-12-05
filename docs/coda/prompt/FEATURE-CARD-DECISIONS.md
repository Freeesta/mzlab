Read docs/coda/BRIEF.md.

# FEATURE-CARD-DECISIONS: Structure drawing, level and note in the feature card

**Goal.** The card of `table card` and of the Card button shows the 2D structure on the parent (`interp/1`), the identification level and the note the user gave the row (`TPDEC`), each with its actor; nothing when the user gave none.

**Why.** FEATURE-CARD-EXPORT renders the card from `feature-slots/1`, `row/2`, `kin-series/1` and `row_traces/2`: the structure slot shows the neutral mass and its sources only, and the user's level and note live in the page (`TPDEC`), not in the table.

**Read first.** `crates/mzlab-feat/src/card/`, `TP_Mine/js/45_tabui_decisioni.js`, `TP_Mine/js/47_tp_struttura.js`, `docs/agenti/mzfeat-table.md` (Card).

**Done means.** 1. A decisions document (existing format if one exists, else a small schema) given to `card_html` and to `--decisions FILE`; empty: the bytes of before. 2. Same bytes on site, app and CLI. 3. Catalogs.

**Out of scope.** Changing how decisions are stored.

**Follow-ups.** Closing step of the brief.
