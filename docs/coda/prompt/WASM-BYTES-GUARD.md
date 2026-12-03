Read docs/coda/BRIEF.md.

# WASM-BYTES-GUARD: The guard on whole-buffer wasm exports sees every shape

**Goal.** `tools/controlla.py` catches every exported wasm function that returns a data-sized buffer, and the ones it misses today are fixed or listed with a reason.

**Why.** The memory rule ("large outputs are written at offset, never returned whole") is kept by this guard alone, and the guard matches one spelling.

**Read first.** `docs/agenti/memory.md` ("Large outputs", the guard line), `tools/api_byte_ammesse.txt`, `tools/controlla.py:143-171` (`static_rules`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- The regex matches only `-> Vec<u8>` / `Result<Vec<u8>>`, and a method only after a literal `#[wasm_bindgen]` line followed by `impl`.
- Missed: `crates/mzlab-feat-wasm/src/run_tp_js.rs:94` `LinkEvidence::table -> Vec<u8>` (a whole `.mzfeat`; its impl is under `#[cfg(feature = "proofs")]` and `#[wasm_bindgen::prelude::wasm_bindgen]`); `Option<Vec<u8>>` (`crates/mzlab-wasm/src/courier.rs:65`); `Box<[u8]>`, `Uint8Array`.
- Data-sized `String` returns are outside the rule: `crates/mzlab-feat-table-wasm/src/lib.rs:202,228,316` (`export_table`, `export_table_auto`, `export_ms2`): 50,000 features x 200 samples x about 12 B is 120 MB of UTF-8 plus the JS string.
- The allow key is the file basename (`lib.rs::state` passes in any crate).
- `tools/moduli/flowtab.toml` says `misura = 463228`; `docs/agenti/wasm-caps-log.md:30` records 511,580 of 512,000 B: 420 B of real room.

**Done means.** 1. The guard follows the attribute path and `cfg` lines, the wider return types, and keys entries as `crate/file::function` (migrate the list). 2. A pytest that feeds each shape above to `static_rules` and fails today. 3. Every export the wider guard finds is either moved to a `write` sink returning `{bytes, sha256}` (pattern: `table_csv`, `crates/mzlab-attributio-wasm/src/lib.rs:320`; same bytes as the CLI, tested) or listed with its reason; `String` exports get their own short allow list with a size reason each. 4. `flowtab.toml` is measured again with `tools/moduli.py --measure`. 5. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`table`: 3,053 B of room.)

**Out of scope.** The Flow mzML inputs (read in blocks already); lowering loose caps.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
