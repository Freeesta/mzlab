Read docs/coda/BRIEF.md.

# WIFF-TOF-READ: read SCIEX TripleTOF, X500R and ZenoTOF `.wiff` blocks

**Goal.** `.wiff` + `.wiff.scan` of SCIEX Q-TOF instruments (experiment codes 8 and 9, blocks marked `ffffffff`) are refused today (`Cause::Tof`, `wiff/scan.rs`; `err.file.wiffScanType`). Read them so non-targeted screening works on those files.

**Why.** External audit of 10 Dec 2026, claim true on main: `TofSampleData::read`, `bin_to_mz` (m/z = ((bin x dt - t0) x a)^2, `TDCInfo`, `TOFCalibrationData` per scan) and `decode_tof_block` exist in `wiff/dad.rs` with synthetic tests (`wiff_synthetic_ci.rs`, `wiff_extraction_full.rs`) but no reader calls them. Also true: `open_wiff` rejects a `.wiff` + `.wiff2` without `.wiff.scan` before `extended::refine` reads `Wiff2SampleInfo` (`err.file.wiffNoScan`).

**Read first.** `docs/agenti/wiff-full-spec.md` (section 4, invariants: sum of counts = `Idx.tic`, max count = `aux_26`), `wiff-variants.md`, `wiff.md`, `docs/agenti/reference-library.md`, `wiff/dad.rs`.

**Do.**
- A TOF experiment becomes a profile or centroid scan with m/z from the per-scan calibration; check both invariants per block and count a block that fails as damaged (`Tally`), never read short.
- Move the `Wiff2SampleInfo` check before the `wiffNoScan` refusal so a `.wiff2`-only file gets a precise message.
- Site, app and CLI the same bytes; `precursori` and mzML metadata for level-2 TOF scans (isolation window from the method, not a fixed value).

**Blocked on.** A real TripleTOF or ZenoTOF `.wiff` with its msconvert mzML in the reference library (`tools/library.py`, owner's Mac to add). Synthetic tests alone do not prove m/z agreement with msconvert.

**Done means.** m/z, intensity and RT of a real Q-TOF file equal msconvert to the tolerance stated in the PR; invariants hold on every block; other `.wiff` unchanged (SHA-256); parity test; `pre_pr.py` green.

**Out of scope.** multi-period methods (WIFF-PERIODS); fixed Q1 window width (FILE-METHOD-FIELDS covers the real Q1 resolution).

**Follow-ups.** Closing step of the brief.
