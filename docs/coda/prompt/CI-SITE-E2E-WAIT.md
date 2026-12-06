Read docs/coda/BRIEF.md.

# CI-SITE-E2E-WAIT: sito-e2e stops holding a runner while it waits

**Goal.** `sito-e2e` (`sito-rust.yml`) polls with `tools/ci_attendi_job.py` until the three `sito-wasm-*` jobs end: 6.1 min per run on a busy runner, 35 runner-hours on 5-6 Dec 2026 (stat-ci). Remove the idle wait without loosening any e2e or the required check `sito`.

**Why.** CI-SOBER (owner, 6 Dec 2026): least total runner time; queued runners are the bottleneck.

**Read first.** `docs/agenti/ci-selection.md`, `docs/agenti/ci-fast.md`, the `sito-e2e` job, `tools/ci_attendi_job.py`, `tools/ci_metrics.py`.

**Options.** A: `needs:` on the three wasm jobs; the install and the native release builds (3.7 min, they overlap the wait today) then run after them, so a site PR ends about 4-5 min later. B: keep the overlap by moving the native builds to a job of their own whose output the e2e can use (`cargo run` must find them fresh: measure). Pick by runner-minutes and wall time measured on a PR run.

**Done means.** Before/after runner-minutes and wall time of `sito-rust` for one commit in the PR body; same e2e list; no check renamed.

**Out of scope.** The e2e contents, the `.wasm` caps.

**Follow-ups.** Closing step of the brief.
