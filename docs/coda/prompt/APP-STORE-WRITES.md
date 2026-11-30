Read docs/coda/BRIEF.md.

# APP-STORE-WRITES: The app says when a notebook or molecule write fails

**Goal.** The desktop store reports a failed write and never replaces a damaged `kv.json` or `molecules.json` with an empty one.

**Why.** On a full or read-only disk the app answers "saved" and the data is gone; one unreadable `kv.json` makes the next save wipe every key.

**Read first.** `crates/mzlab-desktop/src/store.rs`, `rpc_lr.rs` (`lr_kv_set`), `store_tests.rs`; `docs/agenti/study-security.md` (S4 names the same file; do not redo it).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Read in the code, not run.
- `store.rs:349-357` (`write_atomic`): returns nothing; the errors of `create_dir_all`, `write` and `rename` are dropped, no `sync_all` before the rename.
- Callers: `kv_set` (`store.rs:247`, from `rpc_lr.rs:209`) and `molecules("write")` (`store.rs:265`) answer `{}` whatever happened.
- `load` (`store.rs:66`) reads an unparsable `kv.json` as empty, so the next `kv_set` rewrites the file with one key. `molecules("read")` (`store.rs:258`) returns the empty document on any read error.

**Done means.** 1. `write_atomic` returns a `Result`, syncs the temp file before the rename, and the error reaches the page as an `err.*` key with a lang text. 2. A `kv.json` or `molecules.json` that exists but cannot be parsed is set aside as `<name>.bad` (never overwritten) and the user is told once. 3. Tests that fail today, in a new integration test of `mzlab-desktop` named `store_errors`: with the data folder placed under a regular file, `lr_kv_set` is an error; with `kv.json` holding `{`, a `kv_set` leaves the old bytes recoverable; a read error of `molecules.json` is not an empty document. 4. The site keeps these in IndexedDB (`qqq-db.js`), a different store: state that limit in the PR body; no site change. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** The security items C1 and S1-S6; the upload `.part` sweep.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
