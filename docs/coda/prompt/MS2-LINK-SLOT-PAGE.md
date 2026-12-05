Read docs/coda/BRIEF.md.

# MS2-LINK-SLOT-PAGE: The page hands the MS2 links to the feature view

**Goal.** When a Flow run (or a file the user picks beside the table) holds the `ms2links/1` of `features.ms2_link` for the shown table, the feature view of the site, the app and the phone tables page passes it as `links` to `PIPEQC.open` (`TP_Mine/js/36_feature_qc.js`), so the MS2 slot and the row show the links; a links file of another table shows the `err.ms2links.table` message, never a silent mismatch.

**Why.** MS2-LINK-SLOT gave the engine, the CLI flag `--links`, the `links` argument of `table_slots`/`table_row`, the app route and the session option; no page fills that option yet.

**Read first.** `crates/mzlab-feat/src/ms2links/slot.rs`, `TP_Mine/js/36_feature_qc.js` (`open`, `openNative`), `TP_Mine/js/48_tp_slots.js` (`links`), `mzlab/web/telefono-tabelle.js`, `docs/agenti/mzfeat-table.md` (Slots, Linked MS2).

**Already on main.** The engine, the bytes test (`tests/test_feat_slots_wasm.py`, `tests/test_feat_table_wasm.py`), the session option `links` and the slot text.

**Done means.** 1. The pipeline result view and the phone page pass the links of the shown table (matched by the table's SHA-256 or by the run, never by name alone). 2. An e2e test on synthetic fixtures where the MS2 slot shows a link. 3. User-facing text through `lang/` keys.

**Out of scope.** Linking and unlinking by hand (MS2-LINK-UI).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
