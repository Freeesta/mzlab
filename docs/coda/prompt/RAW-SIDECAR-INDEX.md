Read docs/coda/BRIEF.md.

# RAW-SIDECAR-INDEX: the lazy raw modules keep the index open between requests

**Goal.** On the site, a second `api/rawxic`, `rawscan`, `rawms2`, `rawiso`, `rawcomp` or `specpeak` request on the same file does not read and parse the scan table of the `.mzidx` again.

**Why.** Engine audit (`docs/studies/ENGINE_AUDIT_2026_12.md`, 2.2). Each lazy module opens the index per call: `open` in `crates/mzlab-rawxic-wasm/src/lib.rs` runs `Index::open(JsReader(read), size)` and drops it at return, and its siblings do the same. The engine module holds the same index open the whole time. On a DDA file the scan table is the largest part of opening. The cost was read in the code, not measured: measure first.

**Read first.** `mzlab/web/rust-raw.js` (`rawInfo`, how a module is called and with which reader), `crates/mzlab-rawxic-wasm/src/lib.rs`, the other `mzlab-raw*-wasm` crates, `crates/mzlab-core/src/idxread.rs` (`Index::open`), `docs/agenti/wasm-caps.md`, `docs/agenti/measurements-speed.md`, `tests_e2e` tests of `raw xic`.

**Scope.**
- Measure: in Chromium on the synthetic 87 MB HR mzML of `tools/banco_wasm.py`, time 20 `rawxic` requests in a row and the share spent in `Index::open` (a `performance.now()` pair around the export, and one around a no-op export that only opens). Under 10 % of a request: write the numbers in `optimizations-tried.md` and stop.
- Otherwise each module keeps its last opened `Routes` in a `thread_local`, keyed by the file's OPFS name, size and polarity, replaced when another file is asked; the page passes the name. The index of a file removed or rebuilt must not be served: key on what `rust-raw.js` already knows changes (the index size and its build stamp) and drop the entry on the worker's remove message.
- Memory: one index per module at most; say the bytes held for the bench file.
- Same answers byte for byte: the existing parity tests of each route run twice in a row on two files alternately.

**Done means.** Numbers before and after in the PR body; module sizes from the CI size lines inside the growth rule (these modules have little room: `rawxic`, `rawiso`); `python3 tools/pre_pr.py` green. Site only: the app and the CLI hold the index already (state it).

**Out of scope.** Merging the modules back into the engine (owner's cap rules); the initial memory of the modules.

**Follow-ups.** Closing step of the brief.
