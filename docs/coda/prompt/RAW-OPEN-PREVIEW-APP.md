Read docs/coda/BRIEF.md.

# RAW-OPEN-PREVIEW-APP: the app's provisional TIC of a `.raw` from its scan head

**Goal.** Owner, 9 December 2026: a Thermo `.raw` must open as fast as in the vendor's programs. PR #4502 sends the provisional TIC of a maker's sample on the progress board of the app (`crates/mzlab-desktop/src/idx_progress.rs`, `idxbuild_nat.rs`), but takes it after `mzlab_lettori::open_sample` and the reader's whole index. RAW-OPEN-PREVIEW added `mzlab_core::rawreader::early_tic(&mut FileSet)`: the same rt/TIC bits from the scan index and the scan events alone. In `IdxBuilder::build_nat`, before `open_sample`, call `early_tic` on `natives::fileset(&nat.members)` (sample `nat.c == 0`) and `p.early(&rt, &tic)`; keep the `tic_ms1` of the index only when it gave `None`. The hashing thread (`upload::with_parallel_prints`) and the decoding start after it.

**Measures.** On the `.raw` of the data repository and on the synthetic TSQ `.raw` (`crates/mzlab-lettori/tests/common/thermo.rs`): time from `lr_index` to the first `idxprogress` answer with `tic`, before and after (a slowed source, as the `bench_cold.py` throttle, makes the gap visible). One row in `docs/agenti/measurements-speed.md`.

**Read first.** `crates/mzlab-desktop/src/idxbuild_nat.rs`, `idx_progress.rs`, `crates/mzlab-core/src/rawreader/early.rs`, `docs/agenti/tic-provisional.md`.

**Done means.** The `tic` member of `idxprogress` is set before the reader is opened whole and before the fingerprints start (test with a source that records the order of the reads); same numbers as before, bit for bit; the `.mzidx` bytes do not change; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
