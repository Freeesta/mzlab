Read docs/coda/BRIEF.md.

# INDEX-RANGES-PARALLEL: one file, every core

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). The index of one file is built by one thread that decodes the scans in order (`mzidx_reader::rows_before`, then `mzidx::build_after`); several files are built in parallel, one file is not. A 1.6 GB `.raw` spends about 3 s of one core there on an 8-core Mac. Build the scan table and pass 1 of the index over ranges of scans on several threads (one reader per thread: a reader does not cross threads), then merge in scan order, so the `.mzidx` is the same bytes as today.

**Read first.** `crates/mzlab-core/src/mzidx_reader.rs`, `crates/mzlab-core/src/mzidx.rs` (`First`, `build_after`), `crates/mzlab-core/src/mzidx_spill.rs`, `crates/mzlab-core/src/budget_auto.rs`, `crates/mzlab-desktop/src/idxbuild.rs` (`pool_size`), `crates/mzlab-desktop/src/idxbuild_nat.rs`, `docs/agenti/mzidx.md`, `docs/agenti/rust-mzidx.md`, `docs/agenti/optimizations-tried.md` (do not repeat what was tried).

**Watch.** The rows link each MSn scan to its parent across ranges (`Rows::finish` does the linking at the end: keep it there); `First::guess` decides high or low resolution from the first MS1 scans (the decision must be the one the serial build takes: decide once, before the ranges start); the memory budget is shared by the threads; the spill file is written in scan order. The browser has no threads: there the build stays as it is, and the bytes must still be equal.

**Done means.**
- The `.mzidx` of the parallel build equals the serial one byte for byte for 1, 2, 3 and 8 threads, with and without the spill, on the made-up reader of `crates/mzlab-core/tests/mzidx_rows_direct.rs` (every case of that file) and on mzML built by `tools/dati_sintetici.py`; a damaged scan is dropped and counted as today.
- Measured: index time of a synthetic file of at least 1 GB with 1, 2, 4 and all threads (PR body and `docs/agenti/measurements-speed.md`); peak memory not above the serial build by more than the budget says.
- App and CLI use it (`--threads` respected); site unchanged, parity test green.
- `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
