Read docs/coda/BRIEF.md.

# SPECTRUM-EXPORT-REST: the last export formatting left in JS

**Goal.** Two pieces of the spectrum export are still in the page: the instrument-type choice and the adduct names list in `mzlab/web/fair.js`, and the mzFinder SIRIUS table export (`TP_Mine/js/30_untarget_fair.js`), which goes through the thin async wrapper `FAIR.siriusMs`. Move both to the engine.

**Read first.** `docs/agenti/export-data.md`, `docs/agenti/mzfinder-untargeted.md`, `crates/mzlab-lib/src/specexport.rs` (`ADDUCTS`), `crates/mzlab-feat/src/export_ms.rs`, `crates/mzlab-core/src/specwrite.rs`.

**Done means.** 1. `instrumentType` and the adduct names come from the engine tables (one source for site, app, CLI). 2. The mzFinder table export calls the Rust feature-table SIRIUS writer; `FAIR.siriusMs` is removed. 3. Parity test site = app = CLI, byte for byte. 4. Catalogs untouched or regenerated within their guards.

**Out of scope.** New formats; the Flow feature-table exports.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
