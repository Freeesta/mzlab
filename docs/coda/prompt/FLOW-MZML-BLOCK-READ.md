Read docs/coda/BRIEF.md.

# FLOW-MZML-BLOCK-READ: Site Flow steps read an mzML in blocks, after the estimate

**Goal.** The wasm exports of the Flow steps that take a whole mzML as `&[u8]` take a block reader instead, and ask the memory estimate before reading.

**Why.** For a file of size T the page holds about five copies before the Rust estimate can refuse: an over-budget file traps the worker instead of answering `error.memoryBudget`.

**Read first.** `docs/agenti/memory.md` ("Large inputs", "Reading, refusal"), `docs/agenti/wasm-caps.md`; `crates/mzlab-wasm/src/lib.rs:141` (`Engine::open` with `read(offset, len)` through `js_blocks`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Read in the code; sizes are reasoning, not measured.
- Exports: `crates/mzlab-feat-wasm/src/run_ms2.rs:13` (`flow_ms2`), `run_formula.rs:12` (`flow_ms1_rows`), `run_tab.rs:91` (`flow_transitions`), `:106` (`flow_uv_peaks`), each with `mzml: &[u8]`.
- Callers: `flow/lazy/flow-web-ident.js:67-68,174-176`, `flow-web-transitions.js:29-34`, `flow-web-uv.js:34`, `TP_Mine/files/feat-worker.js:214` (`v.slice()`, posted with no transfer list).
- Copies: the parts, the joined blob, the slice, the structured clone, the wasm-bindgen copy; `fits` (`crates/mzlab-feat/src/flow_ms2.rs:218`) runs after all of them. At the page gates (256 MiB ident, 128 MiB transitions and UV) that is about 1.3 GB and 0.64 GB transient.

**Done means.** 1. Measure first: worker linear memory and JS heap for `spectra.ms2` on a 200 MB synthetic mzML (`tools/mzml_grande.py`), in the PR body; if the peak is under 2x the file, say so and reduce the task to the estimate-first part. 2. The exports take `read: Function, size`, estimate, then read; the JS passes the OPFS reader. 3. A Node wasm test that fails today: an over-budget file is refused with `error.memoryBudget` (phase `read`) while linear memory stays below the file size; outputs keep the bytes of `flow run` (`tests/test_read_estimate_wasm.py`, `e2e_flow_web_ident.py`, `e2e_flow_transitions.py`). 4. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`hr`: 1,775,628 of 1,777,664 B, 2,036 B of room: if the change does not fit, move `flow_ms2` to a module with room and say so.)

**Out of scope.** The native signatures; the `.mzfeat` table inputs of the other Flow exports.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
