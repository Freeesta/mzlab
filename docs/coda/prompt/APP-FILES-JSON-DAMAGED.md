Read docs/coda/BRIEF.md.

# APP-FILES-JSON-DAMAGED: The file list of the app survives a damaged `files.json` and reports failed writes

**Goal.** `files.json` gets the treatment `kv.json` and `molecules.json` got in APP-STORE-WRITES: an unparsable file is set aside as `files.json.bad` and the user is told once, and the writes of `list`, `restamp`, `remove`, `clear` and `clear_files` in `crates/mzlab-desktop/src/store.rs` answer their error (today they drop it with `let _ =`).

**Read first.** `crates/mzlab-desktop/src/store.rs` (`load`, `save_files`, `set_aside`, `read_json_object`), `crates/mzlab-desktop/tests/store_errors.rs`, `rpc_lr.rs` (`lr_clear`).

**Done means.** (1) A new test in `store_errors.rs` with `files.json` holding `{`: the old bytes stay in `files.json.bad` and the next `put` does not erase them. (2) `lr_clear` and the file-list operations answer an `err.store.write` error when the disk refuses. (3) Guards not raised.

**Out of scope.** `kv.json` and `molecules.json` (done); the upload `.part` sweep; the security items.

**Follow-ups.** Closing step of the brief.
