Read docs/coda/BRIEF.md.

# STATS-ZERO-VARIANCE: `table.stats` gives a p-value to rows that no file detects

**Goal.** A group whose values are all equal has variance exactly 0 in `table.stats`, so a row absent in every file gets t 0, p 1 (Welch) and no F (ANOVA), never a statistic made of rounding errors.

**Why.** AUDIT-A, S1, reproduced on `origin/main` fef1f149. `mean_var` (`crates/mzlab-feat/src/stat/compare.rs:144-149`) takes `sum / n` and then the squared deviations. For n equal values `log2(pseudo)` the mean misses the value by one rounding step for many n, so the variance is about 1e-30 and not 0, and the zero-variance guards are skipped (`:164` `se2 <= 0.0` in `welch`, `:252` `ssw > 0.0` in `anova`). Measured on a matrix with one row of zeros, default options (pseudocount from the data): Welch 5 vs 10 files: t = 2.9999999999999996, df 9, p = 0.01496 (expected t 0, p 1); 6 vs 12: t = 3.3166, p = 0.00687; ANOVA 5 + 10: F = 13, p = 0.0032; 10 + 10: F = 72, p = 1.05e-7; 3 + 3 + 3 with pseudocount 3000: F = 12, p = 0.008. Of the pseudocounts 1000..1999, 641 give p < 1 at 5 vs 10. Such a row enters the volcano as a hit and moves the q of the real ones.

**Read first.** `crates/mzlab-feat/src/stat/compare.rs` (`mean_var`, `welch`, `anova`, `pseudocount`) and its tests, `crates/mzlab-feat/src/steps/stats.rs`, `crates/mzlab-feat/src/flow_stat.rs`; `grep -n 'stats' docs/agenti/INDICE.md`.

**Done means.** 1. Reproduce first: a unit test with one all-zero row, groups 5 + 10, default `StatsOpts`, asserting t = 0 and p = 1 for Welch and the NaN F of the `ssw == 0` path for ANOVA; it fails today. 2. `mean_var` returns variance exactly 0 when every value of the group is equal (compare minimum and maximum, or subtract the first value before summing). No tolerance that could flatten a real spread: a test with a relative spread of 1e-9 keeps its non-zero variance. 3. The test loops group sizes 2..=20 and pseudocounts 1000..1999 for both tests: no finite t other than 0, no p < 1. 4. A row constant in one group and varying in the other keeps its numbers (pin three in a test written before the change). 5. The golden answers of `table.stats` do not change for rows with spread; a golden row that changes is listed in the PR body with its old and new value. 6. Parity site (.wasm) = app = CLI on a table with one all-absent row, the wasm leg failing, not skipping, in CI; size of the `flowstat` `.wasm` before and after in the PR body (`docs/agenti/wasm-caps.md`).

**Out of scope.** The pseudocount rule, the FDR method, PCA, the fold change; a pseudocount of 0 (t 0, p 1 today, fine).

**Follow-ups.** Closing step of the brief.
