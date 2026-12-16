# Query checks (querychecks/1)

Two checks of a library query, from the MS1 peaks around the precursor: purity of the isolation and isotope score of each candidate formula. Step 2 of #4748; the panel (step 3) comes later.

- Engine: `crates/mzlab-feat/src/interp/querychk.rs` (pure `run`) and `querychk_route.rs` (`route`: JSON request in, `querychecks/1` out). Schema `docs/schemi/querychecks-1.json`.
- Same bytes in `mzlab-cli ms2 checks`, the app op `lr_querychk` and the lazy `.wasm` `querychk` (route `api/querychk`, `mzlab/web/rust-querychk.js`).
- Request: `{precursor, window?: [lo, hi], ms1: [[mz, y]...] (max 20000), formulas?: [ion formula...] (max 200), charge? (1), hr? (true), tag?}`. Errors: key `err.querychk.query`.
- Purity: share of the intensity in the window (default precursor +-0.5) within 5 ppm of the precursor; `chimeric` under 0.8. Isotope score only with `hr`; `null` otherwise.
- The CLI takes the MS1 peaks from a file (`--ms1`, purity of a ±0.5 window) or a whole request (`--request`: `window`, `formulas`, `charge`, `hr`, `tag`); the compact CLI catalog is at its size limit, so no more flags are listed. The caller reads the scan from the raw file. Reading them from a raw file by RT is a follow-up.
- Parity: `tests/dati/query_checks.json` (core), `crates/mzlab-desktop/tests/parity_querychk.rs` (app), `tests/test_querychk_wasm.py` (wasm and CLI).
