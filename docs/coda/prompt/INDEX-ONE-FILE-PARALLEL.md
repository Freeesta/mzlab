Read docs/coda/BRIEF.md.

# INDEX-ONE-FILE-PARALLEL: One large file indexed on several cores

**Goal.** The native index build of one mzML runs on about one core, 0.75 s per 80 MB (about 110 MB/s): several files run side by side, but one 2 GB file waits about 19 s while the other cores idle. First measure where that time goes (`cargo run --profile desktop --example mzml_times -p mzlab-core`); if decoding the spectra dominates, decode blocks of scans on the pool and write them in file order, so the `.mzidx` is the same bytes as the single-thread build and as the site's.

**Read first.** `docs/agenti/rust-desktop.md` (Native `.mzidx` builder, `prepare_parallelo`), `crates/mzlab-core/src/mzidx*.rs`, `docs/agenti/measurements-speed.md` (rows on `mzml_times`), the memory note on `.wasm` ceilings (`docs/agenti/wasm-caps-log.md`): `mzlab-core` changes are measured on the tightest modules.

**Done means.** (1) The breakdown in the PR body. (2) If it pays: native build of one synthetic large file at least 2 times faster on 4 cores, `.mzidx` byte-identical to the single-thread build and to the `.wasm` build (parity test), memory within the budget, the same route in the CLI (`file index`). (3) If it does not: the row closed as discarded in `optimizations-tried.md` with the numbers. (4) No `.wasm` ceiling raised.

**Out of scope.** Vendor readers (`build_nat`): a follow-up row if the mzML path pays.

**Follow-ups.** Closing step of the brief.
