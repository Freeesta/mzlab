Read docs/coda/BRIEF.md.

# APP-STORE-NOTICE-SHOWN: Show the user that the app set a damaged notebook file aside

**Goal.** The app sets an unparsable `kv.json` aside as `kv.json.bad` and answers `err.store.damaged` once on the first `lr_kv_set`. The page opens the notebook at start inside a `try` that hides every error (`mzlab/web/lr.js`, around the `lr_kv_get` call) and the autosave of `/api/notebook` may not show its error, so the user may never read the text. Make the page show the `err.store.damaged`, `err.store.write` and `err.store.read` texts (keys already in `lang/en/errors-file.js`) in the usual message area.

**Read first.** `mzlab/web/lr.js` (`/api/notebook`), `mzlab/web/nb-pendiente.js`, `crates/mzlab-desktop/src/store.rs` (`kv_set`, `notice`), `crates/mzlab-desktop/tests/store_errors.rs`, `docs/agenti/languages.md`.

**Done means.** (1) The message appears once per damaged file and per failed save, with the file name and where the copy went. (2) An e2e step on the app shim with a `kv.json` holding `{` (synthetic). (3) The site is unchanged: its notebook lives in IndexedDB (`qqq-db.js`).

**Out of scope.** The Rust store (done in APP-STORE-WRITES).

**Follow-ups.** Closing step of the brief.
