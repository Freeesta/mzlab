Read docs/coda/BRIEF.md.

# AUDIT-C-LOW: queue the eight parked findings of audit C

**Goal.** Each finding below is a row of `docs/coda/CODA.md` with its ready prompt, as soon as the queue has room (the file stays under 25,600 B). You write rows and prompts only.

**Why.** Audit C (PR #3856, base `fef1f149`) wrote 17 prompts; the queue had room for the most severe ones. These eight (S3, S4 and rule findings) were written and checked, then left out. Their full text is in commit `71f719bb58cb233a5dd83c995ef0fcc1268f7b95`: `gh api 'repos/Freeesta/mzlab/contents/docs/coda/prompt/<ID>.md?ref=71f719bb58cb233a5dd83c995ef0fcc1268f7b95' --jq .content | base64 -d`. The body of PR #3856 holds the evidence.
1. `LIB-IMPORT-LEFTOVERS`, S3: an interrupted library import leaves `<id>.tmp` (52,339,948 B on a 150 MB synthetic MSP) and `<id>.mzlib` in OPFS for ever (`mzlab/web/libreria-worker.js:469-489`, `:284-289`).
2. `CI-CACHE-PR-SAVES`, S3: pull requests save multi-GB caches (`.github/workflows/rust.yml:118,121`, `test.yml:255-258`: 51 saves, 37 GB in 5 h), the quota evicts, hit rates 20-55 %; `test.yml:463-472` can never hit (path list differs from the save at 369-378).
3. `CI-REBUILDS`, S3, after 2: `cargo install` of wasm-bindgen, tauri-cli and cargo-machete (9665 runner-seconds in 100 runs); `tools/prepara_sito.py:92,100` builds without `tools/cargo_wasm.sh` and line 103 with it (24-37 crates recompiled per browser shard on a cache hit); the `prebuilt` jobs gain nothing from their cache (`test.yml:58-68`).
4. `REF-EDGE-CASES`, S4: reference and Rust disagree on a plateau tie (`mzlab/peaks.py:34-40`, `crates/mzlab-core/src/specpeaks.rs:64-84`), `pseudo` 0 (`mzlab/statistica.py:202`), `rt_tol` 0 (`crates/mzlab-core/src/pairing.rs:120-129`), the rise rule (`tools/localmax_reference.py:92`), nearly flat traces (`mzlab/ionfamily.py:1099`).
5. `PFAS-ENGINE`, rule: PFAS scores and classes only in `mzlab/web/pfas-calc.js`; no engine, no CLI.
6. `TRACE-BACKGROUND-ENGINE`, rule, after `EDGES-AREA-ENGINE` if that row is still open: the background of a drawn trace (`mzlab/web/fondo.js:13-71`, used at `grafici.js:46-48`) is JavaScript only and feeds manual areas.
7. `COMPOSITION-PREP-ENGINE`, rule: spectrum preparation and score parameters in `mzlab/web/composizione.js:17-67`.
8. `SPECTRUM-EXPORT-ENGINE`, rule: MGF, MSP, SIRIUS and record exports built in `mzlab/web/workflow.js:253-304` and `fair.js:55-110` beside the Rust writers.

**Read first.** `docs/coda/CODA.md` (the rules above the table); `tools/controlla_coda.py` (header); the eight files from the commit.

**Done means.**
- One PR that touches `docs/coda/` only. Each prompt is restored from the commit and re-checked on the current `main`: a `file:line` that moved is corrected, a finding already fixed is dropped and named in the PR body, a reference to row `AUDIT-C-LOW` in another prompt is set back to the restored id.
- One row per restored prompt, S3 first, notes of one short line; `needs first` as written above.
- If the queue has no room for all eight, add them in the order above and keep this row and file with the shorter list (say so in the PR body).
- `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Fixing any finding; product code, tests and workflows; the small-findings table of PR #3856.

**Follow-ups.** Closing step of the brief: delete your row and this file when the list is empty; the restored rows are the follow-ups.
