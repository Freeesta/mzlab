Read docs/coda/BRIEF.md.

# ISO-GROUPER-QUADRATIC: `isotopes: grouper` of `features.detect` scans every feature per isotope step

**Goal.** The isotope grouper finds the candidates of a step through an order by m/z, so its cost grows with the features times the size of the window, with the same output bytes.

**Why.** AUDIT-A, S3, measured on `origin/main` fef1f149 (4 vCPU, `cli` profile). On a synthetic high-resolution mzML of 50,000 scans giving about 20,000 features, `features.detect` takes 968 ms with the default isotopes and 7,976 ms with `isotopes: grouper` (8 times). `candidates` (`crates/mzlab-feat/src/untargeted/isotopes.rs:97-117`) filters `0..items.len()` for every start row, charge, direction and step, and `half` (`:120-140`) tests `fitted.contains` on each hit: features^2 x charges x steps. At 100,000 features (a dense real sample) the same code is 25 times more work again: minutes per file.

**Read first.** `crates/mzlab-feat/src/untargeted/isotopes.rs` and its tests, the caller in `crates/mzlab-feat/src/pipeline_steps.rs` (`use_grouper`); `docs/agenti/optimizations-tried.md`; `grep -n 'grouper' docs/agenti/INDICE.md`.

**Done means.** 1. Measure first on a synthetic mzML of the size above (`MzmlWriter`; the file stays out of the repo): the `ms` of the step in `report.json`, default and `grouper`. 2. `candidates` looks up the m/z window by binary search on an index sorted by m/z (built once per call of the grouper), then applies the RT test; the result keeps today's order (ascending item index), so every later choice is the same. `fitted` membership is a flag per item, not a list scan. 3. Byte-identical output: goldens of the grouper unchanged, plus a property test that compares old and new `candidates` on random items (equal m/z, the tolerance edge exactly, `tol_da` larger than the ppm window, both directions). Keep the old function in the test module only. 4. Target: the step with `grouper` within 2 times the default on the synthetic file (from 8 times); state the number reached and the time at 100,000 synthetic features. 5. A regression test that counts candidate comparisons on a small case (no timing in CI). 6. Before and after in the PR body and one line in the measurements file of the area (docs <= 25,600 B). 7. Parity site (.wasm) = app = CLI byte for byte (existing tests green, the wasm leg failing, not skipping); size before and after of every `.wasm` that changes (`untargeted`, `hr`; `hr` has about 2 KB of room), caps not raised.

**Out of scope.** The default isotope step, the charge rule of `features.group` (row IONNET-CHARGE2), the `kendrick` window (2.3 s at 100,000 ions, in the audit's small table).

**Follow-ups.** Closing step of the brief.
