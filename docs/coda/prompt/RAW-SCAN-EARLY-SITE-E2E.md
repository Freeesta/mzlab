Read docs/coda/BRIEF.md.

# RAW-SCAN-EARLY-SITE-E2E: site browser test of the early scan before the index

**Goal.** The early scan of a vendor file (`docs/agenti/tic-provisional.md`, "The first scan, before the index") has a browser test only for the app page. Add the site test beside `e2e_tic_provvisorio.py`: drop the synthetic Thermo `.raw` (add a full-scan synthetic `.raw` to `tools/dati_sintetici.py` first if needed), slow the index, and assert that `#scanprov` shows a scan with schema `early_scan/1` before the session, at the apex of the provisional TIC, that a click on the TIC shows the nearest scan, that the first layout puts its spectrum at the clicked time, and that the box is gone after the index.

**Read first.** `mzlab/web/tic-provvisorio.js`, `tic-nativo.js`, `idx-worker.js`, `crates/mzlab-wasm/src/natives_engine.rs`, `crates/mzlab-desktop/tests/shim_first_window.py`.

**Done means.** The test runs in the `browser` job and fails if `native_early_scan` or the op `earlyscan` is removed; the time from drop to first scan on the public Orbitrap file of the reference library is a new row of `docs/agenti/measurements-speed.md`.

**Out of scope.** App page test (exists).

**Follow-ups.** Closing step of the brief.
