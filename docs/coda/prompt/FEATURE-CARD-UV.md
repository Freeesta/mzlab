Read docs/coda/BRIEF.md.

# FEATURE-CARD-UV: The UV-Vis slot of the feature card

**Goal.** `mzlab-cli table card ... --pda FILE [--blank FILE] [--delay MIN]` and the Card button (after Show in the UV-Vis slot) put the `feature-uv/1` answer in the card: lambda max, UV peak, co-eluting rows and an SVG of the spectrum and its difference against the blank.

**Why.** FEATURE-CARD-EXPORT (`crates/mzlab-feat/src/card/`) draws every slot but UV-Vis, which says "Fill it with `mzlab-cli table uv`": the card reads the table and the `.mzidx`, not the DAD.

**Read first.** `crates/mzlab-feat/src/card/`, `crates/mzlab-cli/src/table_uv_cmd.rs`, `docs/agenti/mzfeat-table.md` (Card, UV), `TP_Mine/js/48_tp_slots.js` (`uvCard`).

**Done means.** 1. `card_html` takes the `feature-uv/1` text (empty: none) and the bytes stay those of before without it. 2. Same bytes on site, app and CLI (`tests/test_feat_slots_wasm.py`). 3. Catalogs and help updated.

**Out of scope.** PDF and PNG.

**Follow-ups.** Closing step of the brief.
