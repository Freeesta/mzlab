# External audit of the SCIEX `.wiff` reader, checked point by point (10 Dec 2026)

An outside report on the `.wiff` / `.wiff.scan` reader, written on v1.0.1 (commit 59c1dd2), was checked against `main` (f69b4cb) by reading the code and, for item 1, by measurement. Verdicts below. Numbers come from synthetic files only. The first paper covers `.wiff`, so IDA precursors and speed matter for it.

| # | claim | verdict | what was done |
|---|---|---|---|
| 1 | The index pass (`blocks`) decodes every scan into m/z and intensity only to keep the point count, then the real read decodes it all again | **true.** The first pass must still check the bytes (head, point count, padding, `Tally` damage), but not build the two vectors | fixed in PR 4625: new `Block::Counted`; mzML SHA-256 identical, native convert 1.89 s to 1.65 s (-12 %, 32 MB synthetic pair, 5 runs). Rest of the decoder: row WIFF-SCAN-FAST |
| 2 | The decoder allocates 44 B per point (`pts`, `mz`, `intensity`, f32 and f64 copies), zero-fills before `read_at`, checks bounds per nibble, searches the scale range per point | **true** (`POINT_BYTES = 44`, `zeroed`, `Nibbles::nib`) | row WIFF-SCAN-FAST (measure each step, `.mzidx` unchanged) |
| 3 | The "3x to 5x faster, 8.5 s to 2-3 s" estimate | **to measure.** The native gain of item 1 alone is 12 %; the rest depends on the browser | measured in WIFF-SCAN-FAST |
| 4 | The site probe (`open_probe`) reads all blocks of sample 0 for two facts that sit in the first bytes of the heads | **true** | row WIFF-PROBE-LIGHT |
| 5 | Every `.wiff` on the site downloads `sciex.wasm` and parses the pair twice (engine and module) | **true** (`sciex.sonda` in `lettori-famiglie.js`, `wiffToMzml` in `shell.js`) | in WIFF-PROBE-LIGHT and WIFF-WEB-EXTERNAL |
| 6 | Modern QTRAP files (4500, 5500, 6500+, scheduled MRM, PIS, NL, MS3) take the `variant` route: a whole mzML in OPFS, copied and parsed again, no range copy | **true** (`famigliaEsterna` returns only `aperti` and `thermo`; `sciex.wasm` already exports `Sessions`) | row WIFF-WEB-EXTERNAL (same pattern as SITE-READ-DIRECT of the raw audit) |
| 7 | `mzlab-wasm` carries a second copy of `ole` + `wiff` for the 3200 (60-100 KB) | **to measure** (the code is there; the size is not measured) | step 3 of WIFF-WEB-EXTERNAL |
| 8 | `rlib` in the crate type of `mzlab-lettori-wasm` switches LTO off for `sciex.wasm` | **true, already known** (`wasm-potential.md` section 10; same item as raw audit 4) | step 3 of WIFF-WEB-EXTERNAL, only by CI-measured size |
| 9 | The `.wiff` container is always copied whole to OPFS, so DAD streams of skipped injections are copied too | **true by design** (`wiff-range-copy.md`: the container is small by assumption); the size of a real DAD stream is not measured here | note in WIFF-WEB-EXTERNAL; no row until a real file shows it |
| 10 | The desktop queue writes an mzML of every `.wiff` in the background, against a note in `wiff.md` | **true, the note is outdated** (`conv_queue.rs`, `conv_ensure.rs` queue `.wiff` samples). Owner decision of 9 Dec (raw audit 10): the background conversion stays | `wiff.md` line to correct in the next PR that touches it |
| 11 | OLE2: one 512-byte allocation and read per sector; linear stream lookup; `method_no` 3-4 times per sample; `dad_data` clones the matrix | **true** (`chain_bytes`, `has`, `read_stream`, `open_wiff`, `dad_data`) | row WIFF-OLE-FAST |
| 12 | Scheduled MRM keeps one copy of the time vector per transition and expands out-of-window zeros | **true** (`Blocks::add` pushes `time_min` into every column; `cols_of`) | row WIFF-SMRM-MEMORY |
| 13 | IDA: `DDERealTimeData` is decoded by `dde_records` but never used, so product-ion scans of IDA runs have no precursor | **true** (`dependent_scans` sets `precursor = None`; `not_carried` says so) | row WIFF-IDA-PRECURSOR |
| 14 | TripleTOF, X500R, ZenoTOF: `TofSampleData` and `decode_tof_block` exist and are tested but no reader calls them; blocks are refused as `Cause::Tof` | **true.** Needs a real Q-TOF file with its msconvert mzML to check m/z | row WIFF-TOF-READ (CODA-2: needs the file in the library) |
| 15 | A `.wiff` + `.wiff2` without `.wiff.scan` is refused before `Wiff2SampleInfo` is read | **true** (`open_wiff`, then `extended::refine`) | in WIFF-TOF-READ |
| 16 | The Q1 window is fixed at +-0.35 | **true, documented** (`wiff.md`: "the Q1 one is not read") | already in CODA-2 as FILE-METHOD-FIELDS |
| 17 | Methods with several periods are refused | **true** (`err.file.wiffPeriods`) | row WIFF-PERIODS (CODA-2: needs a real file) |

Rows added: WIFF-IDA-PRECURSOR, WIFF-SCAN-FAST, WIFF-PROBE-LIGHT, WIFF-WEB-EXTERNAL, WIFF-OLE-FAST, WIFF-SMRM-MEMORY (CODA.md); WIFF-TOF-READ, WIFF-PERIODS (CODA-2.md).

Order for the paper: WIFF-IDA-PRECURSOR first (correctness of MS2 on IDA files), then WIFF-SCAN-FAST and WIFF-WEB-EXTERNAL (speed and disk use on the site).
