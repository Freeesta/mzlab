Read docs/coda/BRIEF.md.

# PILLARS-SLOT-PAGE: The page hands the pillars to the link slot

**Goal.** When a Flow run holds the `pillars/1` of `tp.pillars` for the shown table (or the user picks one beside it), the feature view of the site, the app and the phone tables page passes it as `pillars` to `PIPEQC.open` (`TP_Mine/js/36_feature_qc.js`), so the link slot of the Slots tab shows the three pillars of the row; a pillars file of another table shows the `err.pillars.table` message, never a silent mismatch.

**Why.** SLOTS-PILLARS gave the engine (`slots_link.rs`), the CLI flag `table slots --pillars`, the `pillars` argument of `table_slots`, the app route, the session option and the slot text; no page fills that option yet.

**Read first.** `crates/mzlab-feat/src/slots_link.rs`, `TP_Mine/js/36_feature_qc.js` (`open`, `openNative`), `TP_Mine/js/48_tp_slots.js` (`pillars`), `flow/lazy/flow-views-pillars.js`, `docs/agenti/mzfeat-table.md` (Slots, Link to parent). MS2-LINK-SLOT-PAGE wired `links` the same way (`useLinks` of the session, `flow/lazy/flow-views-features.js`, `mzlab/web/telefono-tabelle.js`): reuse its path.

**Done means.** 1. The pipeline result view and the phone page pass the pillars of the shown table (matched by the run or by the table's SHA-256 in `pillars/1` `table.sha256`, never by name alone). 2. An e2e test on synthetic fixtures where the link slot shows the three pillars. 3. User-facing text through `lang/` keys.

**Out of scope.** A combined score; changing `pillars/1`.

**Follow-ups.** Closing step of the brief.
