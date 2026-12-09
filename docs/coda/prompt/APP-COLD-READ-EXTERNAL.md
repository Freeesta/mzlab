Read docs/coda/BRIEF.md.

# APP-COLD-READ-EXTERNAL: a cold file on an external disk is read in a row

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). Measured on the owner's Mac by the chat of PR 4502: a 1.6 GB `.raw` on a USB SSD (exFAT) takes 26 s to index cold in one trial and 8 s in another, 3.2 s warm, always with 5.7 s of CPU, while the disk reads the whole file in a row in 4.4 s (360 MB/s). Suspect: the file is memory-mapped (`crates/mzlab-desktop/src/mapped.rs`, `natives::fileset`) and read by scattered page faults with no read-ahead, while a second thread hashes it from the start (`upload::with_parallel_prints`). Make the cold opening read the file once, in order, with large reads.

**Read first.** `crates/mzlab-desktop/src/mapped.rs`, `crates/mzlab-desktop/src/natives.rs`, `crates/mzlab-desktop/src/idxbuild_nat.rs`, `crates/mzlab-desktop/src/idxbuild.rs`, `crates/mzlab-core/src/upload.rs` (`with_parallel_prints`, `impronte`), `crates/mzlab-core/src/blocks.rs`, `docs/agenti/thermo-speed.md`.

**Try, in this order, and keep what the measure supports.** (1) `madvise` SEQUENTIAL / WILLNEED on the mapping (macOS: also `fcntl(F_RDAHEAD)`; Windows: `PrefetchVirtualMemory` or `FILE_FLAG_SEQUENTIAL_SCAN` reads); (2) let the hashing thread be the one that warms the cache, ahead of the decoder (the decoder then reads from memory), with reads of several MB; (3) plain buffered reads in order instead of the mapping for the first pass. `unsafe` only in a small isolated module with tests.

**Measures.** A bench that opens a file cold and prints wall time, CPU time and bytes read: on Linux drop the page cache of the file (`posix_fadvise(DONTNEED)`) and slow the source with a wrapper that charges a seek cost, so the cloud can tell scattered from sequential; on the owner's Mac the real trial (unplug and replug the disk or `sudo purge`, run by the owner: ask the coordinator). Before and after in the PR body and one row in `docs/agenti/measurements-speed.md`.

**Done means.** Cold opening within 1.5 times the time to read the file in a row on the bench (and on the Mac trial when the owner runs it); warm opening not slower; the `.mzidx` bytes and the fingerprints unchanged (existing parity tests green); the same code path for mzML and vendor files where it applies. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
