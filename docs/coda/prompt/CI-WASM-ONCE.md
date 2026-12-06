Read docs/coda/BRIEF.md.

# CI-WASM-ONCE: one build of each .wasm per push

**Goal.** The same site `.wasm` are compiled by several jobs of one push: `browser site` (test.yml, no wasm-opt), `sito-wasm-*` (sito-rust.yml), `rust-wasm` (rust.yml), `wasm-*` (pages.yml on main). Measure which builds give the same bytes (SHA-256, same commit) and build each once, or explain in the PR why a pair cannot share. Also look at the third-party crate cache for the parallel lanes of `prebuilt` (one `CARGO_TARGET_DIR` per lane, no cache today) and at nightly jobs that repeat push jobs.

**Why.** CI-SOBER (owner, 6 Dec 2026): 1,121 runner-hours on 5-6 Dec, of which Rust builds the largest part.

**Read first.** `docs/agenti/ci-selection.md`, `docs/agenti/ci-fast.md`, `docs/agenti/optimizations-tried.md` (the single upstream build was estimated and discarded: do not redo it), `tools/ci_prebuilt.py`, `tools/ci_metrics.py`.

**Done means.** Before/after runner-minutes for one commit; byte-identical `.wasm`; no required check renamed or loosened.

**Out of scope.** The release profile, the `.wasm` caps.

**Follow-ups.** Closing step of the brief.
