Read docs/coda/BRIEF.md.

# THREADS-ALL-CORES: Let the app and the CLI use more than four threads

**Goal.** Index builds, Flow runs and the live scheduler take "cores - 1, at most 4" threads (`idxbuild.rs` `pool_size`, `flow_run.rs`, `mzlab-cli` `flow_live.rs`, `mzlab-core` `budget_auto.rs`). On 8-12 cores half the machine idles. On 4 vCPU the index build of 13 files scales 2.4 times from 1 to 3 threads and `features` uses 3.3 cores of 4. Replace the fixed 4 with a number that follows the cores and the memory budget the engine already computes, one core left to the window.

**Read first.** `docs/agenti/rust-desktop.md` (Native `.mzidx` builder), `docs/agenti/requirements.md` (old-PC measurements: they must not get worse), `crates/mzlab-core/src/budget_auto.rs`, `docs/agenti/optimizations-tried.md` (allocator row).

**Done means.** (1) One function gives the thread count (cores, budget, a stated upper bound); every cap above calls it. (2) Outputs identical bytes at 1, 4 and 8+ threads (extend the existing "several files together" tests). (3) Measured on a machine with at least 8 cores (a macOS or larger runner; say which) with synthetic data: index of 12 files and `features`, before and after, one row in `measurements-speed.md`; `tools/measure_old_pc.py` unchanged on 1-2 cores. (4) If the gain on 8 cores is under 20 %, close the row as discarded with the numbers.

**Out of scope.** The `.wasm` workers of the site; a user setting for the thread count.

**Follow-ups.** Closing step of the brief.
