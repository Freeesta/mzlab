Read docs/coda/BRIEF.md.

# WIFF-SMRM-MEMORY: less memory for scheduled MRM with many transitions

**Goal.** A scheduled MRM sample with hundreds of transitions keeps a copy of the retention-time vector for every transition, and expands out-of-window zeros first. Make memory follow the points actually recorded.

**Why.** External audit of 10 Dec 2026, claim true on main: `Blocks::add` in `crates/mzlab-core/src/wiff/run_extended.rs` pushes `r.time_min` into `col.0` of every column, so 500 transitions x 3000 cycles hold 1.5 million duplicated times; `cols_of` (`scan_extended.rs`) expands the negative run tokens `-(run + 0.01)` into `(pos, 0.0)` pairs; `into_chromatograms` (`chromatograms.rs`) allocates a `keep: Vec<bool>` per transition when `trim_scheduled` is on.

**Read first.** `run_extended.rs`, `scan_extended.rs`, `chromatograms.rs`, `crates/mzlab-core/tests/wiff_scheduled.rs`, `wiff_sparse_*.rs`, `docs/agenti/wiff-variants.md`.

**Do.** Keep one time vector per experiment and per column the cycle indices (or the sparse runs) instead of times; skip zeros of runs outside the window as they are read; trim by window while building. Chromatogram values and the `trim_scheduled` result must not change.

**Done means.** Chromatograms, `.mzidx` and mzML SHA-256 identical on the scheduled fixtures of `tools/wiff_riferimento.py`; peak memory (native, `/usr/bin/time -v`) and wasm memory on a synthetic 500-transition, 3000-cycle sample, before and after, in the PR; `wiff_scheduled.rs` and `wiff_sparse_*.rs` pass; no `.wasm` cap raised; `pre_pr.py` green.

**Out of scope.** the decoder and container speed (WIFF-SCAN-FAST, WIFF-OLE-FAST).

**Follow-ups.** Closing step of the brief.
