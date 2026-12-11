# WIFF-READ-FAST: parts

The full prompts of the rows merged into `WIFF-READ-FAST` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/WIFF-READ-FAST.md`.

## WIFF-SCAN-FAST: faster decoding of `.wiff.scan` blocks, same bytes out

**Goal.** The 64 MB synthetic `.wiff` (`tools/wiff_grande.py`, 6000 scans x 3333 points) is the slowest reader per MB (8.5 s in headless Chromium, `docs/agenti/measurements-speed-raw.md`; `.D` of the same scan count: 53 ms). Make it several times faster with a byte-identical `.mzidx` and mzML.

**Why.** External audit of 10 Dec 2026, claims checked on main. TRUE: the decoder builds `Vec<(u64, u32)>` (16 B per point), then `mz` and `intensity` (`wiff/scan.rs` `read_sized`), then `spectrum_of` (`wiff/run.rs`) adds an f32 and an f64 copy (`POINT_BYTES = 44`); `zeroed(len)` zero-fills before `read_at` and allocates per block; `Nibbles::nib` bounds-checks per nibble; the range of each point is found by a linear search over at most 3 ranges. ALREADY DONE (PR of this audit): the first pass of `blocks()` no longer builds m/z and intensity (`Block::Counted`).

**Read first.** `wiff/scan.rs`, `wiff/run.rs` (`spectrum_of`), `wiff/reader.rs`, `docs/agenti/measurements-speed-raw.md` (rows of `wiff_grande`), `docs/agenti/wiff.md` (nibble codec).

**Do (measure each step, keep only what wins).**
1. Counting pass without `pts`: validate the stream (points = head count, bytes used, `PADDING` rule, `Tally`) while counting, no allocation; keep one scratch buffer for the read.
2. Second pass: decode straight into `mz` and `intensity` with capacity `n`; drop the zero fill (`try_vec` then `read_at`, still memory-budget checked); compute the bin where each range's scale changes once per block.
3. Byte-wise fast path of `Nibbles` when aligned.
4. `spectrum_of`: avoid the f64 `wide` copy when not needed.

**Done means.** `.mzidx` SHA-256 and mzML identical before and after on `wiff_grande` and the `wiff_*` tests (`wiff_damaged`, `wiff_truncated`, `wiff_sparse_*` pin the damage rules); median [min-max] of N=10 interleaved runs in headless Chromium and native CLI in `measurements-speed-raw.md`; no `.wasm` cap raised; `pre_pr.py` green.

**Out of scope.** TOF blocks, OLE container (WIFF-OLE-FAST).

**Follow-ups.** Closing step of the brief.

## WIFF-PROBE-LIGHT: a SCIEX probe that reads a few bytes, not sample 0

**Goal.** On the site, `M0.probe("sciex")` (`open_probe` in `crates/mzlab-lettori-wasm/src/reading.rs`) builds `blocks` over the whole of sample 0 to learn two facts: a scan whose head version is not 2, and a first MRM block that starts sparse (`scan::sparse_head`). With a heavy sample 0 that costs seconds of reads and decoding that is thrown away. Answer from the heads only.

**Why.** External audit of 10 Dec 2026, claim true on main (`wiff/reader.rs` `blocks`, `tests/test_wiff_sonda_leggera.py`). The version sits in bytes 4..8 of each scan head (`scan::head`) and the sparse test needs 4 bytes of the first MRM block of each experiment.

**Read first.** `wiff/reader.rs` (`blocks`, `open_probe` callers), `wiff/scan.rs` (`head`), `mzlab/web/lettori-famiglie.js` (`sciex.sonda`), `tests/test_wiff_sonda_leggera.py`, `docs/agenti/wiff-variants.md`.

**Do.**
- Add a head-only function in `scan.rs` (read `HEAD_MAX` bytes per record, no stream) and use it for the probe; the full `blocks` stays for the real open.
- The probe answer must equal today's for every fixture, including damaged blocks (a damaged block still counts as before: decide with the tests, never silently).
- A scan block with a head version other than 2 anywhere in sample 0 still gives `"variant"`: if the first-blocks-only rule would miss one, read every head (still no stream decoding) and say so in the PR.

**Done means.** Same probe verdict on all `wiff_*` fixtures and `test_wiff_sonda_leggera.py`; bytes read by the probe measured before and after (reads to JS and ms, N=10, headless Chromium) in `measurements-speed-raw.md`; `.wasm` cap unchanged or lower; `pre_pr.py` green.

**Out of scope.** moving SCIEX to the external reader (WIFF-WEB-EXTERNAL).

**Follow-ups.** Closing step of the brief.

## WIFF-OLE-FAST: faster OLE2 container reading and fewer repeated lookups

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

## WIFF-SMRM-MEMORY: less memory for scheduled MRM with many transitions

**Goal.** A scheduled MRM sample with hundreds of transitions keeps a copy of the retention-time vector for every transition, and expands out-of-window zeros first. Make memory follow the points actually recorded.

**Why.** External audit of 10 Dec 2026, claim true on main: `Blocks::add` in `crates/mzlab-core/src/wiff/run_extended.rs` pushes `r.time_min` into `col.0` of every column, so 500 transitions x 3000 cycles hold 1.5 million duplicated times; `cols_of` (`scan_extended.rs`) expands the negative run tokens `-(run + 0.01)` into `(pos, 0.0)` pairs; `into_chromatograms` (`chromatograms.rs`) allocates a `keep: Vec<bool>` per transition when `trim_scheduled` is on.

**Read first.** `run_extended.rs`, `scan_extended.rs`, `chromatograms.rs`, `crates/mzlab-core/tests/wiff_scheduled.rs`, `wiff_sparse_*.rs`, `docs/agenti/wiff-variants.md`.

**Do.** Keep one time vector per experiment and per column the cycle indices (or the sparse runs) instead of times; skip zeros of runs outside the window as they are read; trim by window while building. Chromatogram values and the `trim_scheduled` result must not change.

**Done means.** Chromatograms, `.mzidx` and mzML SHA-256 identical on the scheduled fixtures of `tools/wiff_riferimento.py`; peak memory (native, `/usr/bin/time -v`) and wasm memory on a synthetic 500-transition, 3000-cycle sample, before and after, in the PR; `wiff_scheduled.rs` and `wiff_sparse_*.rs` pass; no `.wasm` cap raised; `pre_pr.py` green.

**Out of scope.** the decoder and container speed (WIFF-SCAN-FAST, WIFF-OLE-FAST).

**Follow-ups.** Closing step of the brief.
