Read docs/coda/BRIEF.md.

# LIB-IMPORT-LEFTOVERS: an interrupted library import never frees its storage

**Goal.** A spectral-library import that is interrupted (reload, closed tab, restarted worker, full storage) leaves no file in browser storage, and a failed write never leaves a handle open.

**Why.** Audit C, S3 (storage lost, 100 MB and more), on origin/main `fef1f149`. Measured on the built site: a 150 MB synthetic MSP, page reloaded at 40 %: `<id>.tmp` 52,339,948 B and `<id>.mzlib` stay in the OPFS root after two more loads; `LIB.call("list")` is empty, so nothing shows or removes them. With `?libjs=1` a 32 MB `<id>.peaks` stays the same way. A multi-GB library stopped at 90 % holds GBs that also count against the file archive.

**Read first.** `docs/agenti/libraries.md` and `mzlab/web/libreria-worker.js` only at these lines:
- 469-489 `runImport`: `<id>.tmp` and `<id>.mzlib` are removed only by its own `catch`; nothing runs after a reload.
- 284-289 `listLibraries`: lists `*.info.json` only, a damaged one is "ignored"; no sweep exists (the CLI twin has one: `crates/mzlab-cli/src/idx_cache.rs:122`).
- 264-277 `Sink` and `writeSmall`: no `try/finally`, the write result is unchecked (line 448 `openSyncFile` checks it). Chromium throws `QuotaExceededError` from `write`: the handle stays open and the file locked.
- 614 migration: `writeSmall` truncates the old `.info.json` before the write that can fail, so the old library disappears from the list.
- `mzlab/web/libreria-cartella.js:112-118` `write`: same pattern.

**Done means.**
- At worker start (after `probeOpfs`), files named `lib*` with a library suffix (`.tmp`, `.mzlib`, `.peaks`, `.idx`, `.meta.json`) whose `<id>.info.json` is missing or unreadable are removed; a file another tab holds open (`NoModificationAllowedError`) is left alone; each removal is logged (name, bytes) where Diagnostics shows it.
- `Sink`, `writeSmall` and the folder `write` close their handle in `finally`, treat a short write as storage full, and remove the partial file; `.info.json` is replaced only after its new bytes are written (write a side file, then swap), in import and in migration.
- A storage-full import answers with the existing storage-full message key, not a raw exception.
- New e2e test (model: `tests_e2e/e2e_libreria_wasm.py`): import a synthetic MSP, reload mid-import, load again, assert the OPFS root holds no `lib*` file; the same with `?libjs=1`; with CDP `Storage.overrideQuotaForOrigin` set below the library size, assert the error key and an empty root. It fails on `fef1f149` and passes after.
- Native side: check how the app and `mzlab-cli` write a `.mzlib` (staged file, then rename) and what they leave after a kill; state it in the PR body, and fix it with a test if a partial file can stay under the final name.
- `docs/agenti/libraries.md` says what is swept and when. `python3 tools/pre_pr.py` green; guards not raised (startup list `L`, doc sizes).

**Out of scope.** The library format, search and scores; the JS fallback itself (row `LIB-JS-FALLBACK`); the file archive (`archivio.js`), whose writes are already checked.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
