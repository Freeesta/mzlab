Read docs/coda/BRIEF.md.

# WIFF-OLE-FAST: faster OLE2 container reading and fewer repeated lookups

**Goal.** Opening a `.wiff` with many injections (100-200) or a large DAD stream costs thousands of small allocations and reads. Cut them without changing any output.

**Why.** External audit of 10 Dec 2026, claims true on main: `Ole::chain_bytes` (`crates/mzlab-core/src/ole.rs`) allocates a 512-byte `Vec` and calls `read_at` for each sector (about 30,000 for a 15 MB stream); `Ole::has` and `read_stream` search `streams` linearly; `method_no` (`wiff/mod.rs`, `wiff/extended.rs`) runs 3-4 times per sample and may re-read `SampleN/Idx`; `WiffReader::dad_data` clones the whole `DadData` (`wiff/reader.rs`).

**Read first.** `ole.rs`, `wiff/mod.rs` (`open_wiff`, `method_no`, `borrow_agrees`), `docs/agenti/wiff-sample-choice.md` (listing timings), `crates/mzlab-core/tests/wiff_by_sector.rs`.

**Do (measure each, keep only what wins).**
1. `chain_bytes`: `Vec::with_capacity`, read runs of contiguous sectors in one `read_at`; keep the loop guards (a chain loops at most one pass, `cap`).
2. Index `streams` by path (later stream of the same path still wins, as in the doc comment of `read_stream`).
3. Compute `method_no` once per sample in `open_wiff` and pass it down.
4. `dad_data`: share with `Arc` if the trait allows; otherwise leave and say why.

**Done means.** Same outputs (`.mzidx` and listing JSON SHA-256) on the synthetic multi-sample files of `tools/wiff_grande.py` (e.g. 100 samples); `wiff_by_sector` and the corrupted-container tests pass; listing and open times, native and wasm, N=10 interleaved, in `measurements-speed-raw.md`; no `.wasm` cap raised; `pre_pr.py` green.

**Out of scope.** the scan decoder (WIFF-SCAN-FAST), the site route (WIFF-WEB-EXTERNAL).

**Follow-ups.** Closing step of the brief.
