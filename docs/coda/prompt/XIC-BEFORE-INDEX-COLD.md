Read docs/coda/BRIEF.md.

# XIC-BEFORE-INDEX-COLD

**Goal.** **Goal.** `docs/agenti/xic-before-index.md`: the XIC read from the scans before the index warms each range of the file in 1 MiB blocks in file order (`readerxic_par::Warm`). It was measured only on Linux with a warm cache. Measure it where the owner works: a vendor file of 1 GB or more on an external USB disk (exFAT) on macOS, cold (unmount and mount before each run), and on Windows. Compare 1 thread, all cores, with and without `--no-warm` (`cargo run --release --example raw_xic_times --features thermo -p mzlab-core`), against one ordered read of the file (`dd`).
**Read first.** `crates/mzlab-core/src/readerxic_par.rs`, `crates/mzlab-desktop/src/in_order.rs` (PR 4515: positioned reads in order for the fingerprint thread), `crates/mzlab-desktop/src/nat_xic.rs`.
**Choices already made.** Results never change (bit for bit the index); only the order and size of reads may. No real file name, size or scan count in public text.
**Done means.** A table of cold and warm times in the PR body (synthetic or anonymous sizes only); if cold with all cores is slower than one ordered read plus the decode time, change the read plan (fewer readers when cold, bigger blocks, or reading through `in_order`) and show the new numbers; `python3 tools/pre_pr.py` green.
**Out of scope.** Anything not named in the goal.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A test proves it. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
