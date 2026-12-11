Read docs/coda/BRIEF.md.

# WIFF-SCAN-FAST: faster decoding of `.wiff.scan` blocks, same bytes out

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
