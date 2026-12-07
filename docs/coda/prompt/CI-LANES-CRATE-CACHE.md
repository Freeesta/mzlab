Read docs/coda/BRIEF.md.

# CI-LANES-CRATE-CACHE: what is left of CI-WASM-ONCE

**Goal.** Measure and, where it pays, do: 1. a cache of the third-party crates only (no workspace crates) for the parallel lanes of the `prebuilt` jobs of `test.yml` (one `CARGO_TARGET_DIR` per lane, no cache since #4123); 2. the test site of `browser-site` (test.yml) from the `.wasm` that `sito-wasm-*` build in the same push, which needs both in one workflow and changes the tested bytes (wasm-opt), so compare first; 3. nightly jobs (`notte.yml`, `wasm-nightly.yml`) that repeat a push job of the same commit.

**Why.** CI-SOBER (owner, 6 Dec 2026): least total runner time. `prebuilt` was 174 runner-hours in two days (5-6 Dec, stat-ci).

**Read first.** `docs/agenti/ci-selection.md`, `docs/agenti/ci-fast.md`, `docs/agenti/optimizations-tried.md` (the single upstream build and the old `prebuilt` target caches were measured and dropped), `tools/ci_prebuilt.py`, `tools/ci_metrics.py`.

**Done means.** Before/after runner-minutes for one commit in the PR body; byte-identical outputs; no test or required check loosened; what does not pay goes to `optimizations-tried.md`.

**Out of scope.** The release profile, the `.wasm` caps.

**Follow-ups.** Closing step of the brief.
