Read docs/coda/BRIEF.md.

# THERMO-SRM-KEYS: SRM-from-scans: transitions found by key, index not cloned

**Goal.** `crates/mzlab-lettori/src/srm.rs` no longer searches its transition list per point (scans x points x transitions) and no longer clones the whole index (`to_vec()`, strings included) before it knows a scan is SRM.

**Why.** An SRM-only run with many transitions walks the list for every point. A first try (a sorted (Q1 cell, Q3 cell) list with binary search, plus collecting only the SRM rows) gave the same answers but grew every lettori `.wasm` by about 4 KB (thermo 781,184 B against 778,240 B), so it was dropped from THERMO-PARENT-LOOKUP.

**Read first.** `docs/agenti/measurements-speed-raw.md` ("Parent-scan lookup"), `docs/agenti/wasm-caps.md`, `docs/agenti/optimizations-tried.md`.

**Done means.** 1. Measure first on a synthetic SRM run (a builder in the tests). If the gain is under 1.3x, record it as discarded in `optimizations-tried.md`. 2. Otherwise key the transitions by (polarity, CE, Q1 cell, Q3 cell, one tolerance each, neighbouring cells checked, first match kept) in no more bytes than the modules have room for, or move the grouping into a place that is not shared by every reader. 3. The chromatograms keep their SHA-256 on every existing SRM test. 4. `.wasm` bytes before and after in the PR body; no cap raised.

**Out of scope.** The parent-scan lookup (done).

**Follow-ups.** Closing step of the brief: delete your row and this file.
