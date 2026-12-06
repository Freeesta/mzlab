Read docs/coda/BRIEF.md.

# CI-SOBER: the CI does the least total work per change

**Goal.** Cut the total runner time of the GitHub CI (runner-hours, not only the wall clock) without loosening anything: run only the jobs and tests a change can affect, never compile the same thing twice, keep caches that pay and drop those that do not. Every required check (javascript, pytest 3.11 and 3.14, browser chromium, rust-ok, tsc) still reports on every PR, and `main` still runs everything.

**Why.** Owner decision of 6 Dec 2026 (permacomputing principle "not doing"): less energy and fewer queued runners. Measured on 5-6 Dec: 982 runner-hours in two days (tests 439, rust 243, site-rust 191, pages 63, desktop 45); queueing for runners is the bottleneck.

**Read first.** `docs/agenti/ci-selection.md`, `docs/agenti/ci-fast.md`, `docs/agenti/optimizations-tried.md` (do not redo what is there), `tools/ci_metrics.py` (subcommands `riepilogo` and `percorso`, over the orphan `stat-ci` branch; caches are read from its `cache` events, `gh api .../actions/caches` is blocked), the workflows in `.github/workflows/`.

**Ideas to measure (one PR may take the best one or two).** 1. Path-based selection for every heavy job: a docs-only or queue-only change runs no Rust or browser build, the required job still reports green by a cheap "nothing to do" step. 2. Build the test site once per run and hand it to both browser shards as an artifact. 3. A cache of third-party crates only for the parallel build lanes (`CARGO_TARGET_DIR` per lane). 4. Same `.wasm` built in two workflows of one push: build once, reuse by SHA-256. 5. Cancel superseded runs of the same branch (`concurrency`), and check the schedule of nightly jobs for duplicates of push jobs.

**Done means.** Before/after runner-minutes for the same commit from `ci_metrics.py`, in the PR body and `ci-fast.md`; byte-identical `.wasm` and site outputs (SHA-256) before and after; no test skipped, removed or made optional, and no required check name changed; one queue row per idea left for later.

**Out of scope.** The release profile, test contents, the `.wasm` caps.

**Follow-ups.** Closing step of the brief.
