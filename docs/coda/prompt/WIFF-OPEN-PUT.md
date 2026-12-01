Read docs/coda/BRIEF.md.

# WIFF-OPEN-PUT: Open selected: the copy check and the stub write

**Goal.** After the index is opened ahead (`rust-ahead-slots.js`), `tests_e2e/e2e_wiff_choose.py` still prints about 300 ms for "Open selected -> 4 rows listed". The engine part is gone (no `open_index`, no second attach at Open); what is left is in the worker ops of the opening. Measured with a temporary timer around each worker op (4 ticked samples of a synthetic pair, ops overlap): `lr_put` 4 calls, 331 ms in all (`putHeld` in `rust-nativo.js`: `copyMember` finds the stores in place and re-checks them with `known`, then the stub is written with `ARCH.put`), `lr_index` 116 ms (adopt move, `lrOpen`), `lr_method_warnings` 3 calls, 106 ms, `lr_entry` 4 calls, 42 ms, `idxopen` 4 calls, 28 ms, `lr_items` 11 ms.

**Read first.** `docs/agenti/wiff-sample-choice.md` (Copy ahead, Index ahead), `docs/agenti/map-loading.md`, `mzlab/web/rust-nativo.js` (`putHeld`, `copyMember`, `known`), `mzlab/web/rust-prefetch.js`, `mzlab/web/rust-worker.js` (`lr_put`, `lr_method_warnings`, `lr_entry`).

**Done means.** 1. Re-measure first and put the split in the PR body. 2. Do the cheap checks and the stub write of a sample whose copy is complete while the dialog is open, or make Open skip them when nothing changed since (same stores, sizes, dates); no change to the byte content of any store, stub or index; the dialog never blocks; at most 2 jobs at once; no visible status text. 3. A node or e2e test that Open after the background load does no copy re-check per member and that the time from Open to the rows listed drops; tests for a failure mid-way, two dialogs at once, Open in the copy phase, reopening after X. 4. `.wasm` caps only by the CI-measured size; `commands --json` compact under 33,000 B; docs under 25,600 B.

**Out of scope.** The picker wording (WIFF-PICKER-POLISH); the copy and the index themselves.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells.
