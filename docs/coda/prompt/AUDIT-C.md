Read docs/coda/BRIEF.md.

# AUDIT-C: Audit web JS, Python tools, tests and CI

**Goal.** Find the real bugs and performance bottlenecks of the web interface, the Python references and tools, the tests and the CI, with weight on page load and large files, and turn each group into a ready CODA row plus a DEV prompt. You write findings and prompts only; you edit no product code.

**Why.** The site is the face most users see first: a slow first paint, a frozen tab or a lost file on a big batch loses them. A wrong reference or a test that cannot fail hides the bugs of the other two audits.

**Read first.** `docs/coda/AUDIT.md` (method, evidence, output format, stopping rule: follow it exactly). Then `grep -n 'load\|memory\|worker\|OPFS\|measurement\|test\|CI' docs/agenti/INDICE.md` and only the matching area files (`measurements-speed-site.md`, `memory-choices.md`, `memory-limits.md`, `test.md`, `ci-fast.md`, `ci-selection.md`); `docs/agenti/optimizations-tried.md`.

**Scope.** `mzlab/web/` (except `vendor/`, `elements.js`, `esempi/`), its workers and service worker; `mzlab/*.py`, `tools/golden.py`, `tools/*_reference.py`, `tools/*.py`; `tests/`, `tests_e2e/`, `.github/workflows/`.
Hot spots to check one by one: work on the main thread that belongs in a worker; `postMessage` copies of large buffers instead of transfers; OPFS writes not awaited or not closed; listeners, timers and object URLs never released (heap growth across ten files); full redraws on hover or drag; logic in JS that should be in Rust (a rule violation, also a parity risk); module loads before first paint; Python references that disagree with Rust on edge cases (empty input, NaN, ties) so the parity test agrees by accident; tests that cannot fail (asserting on their own fixture, `skip` paths reachable in CI, wasm legs that skip instead of fail); slow tests and CI jobs that rebuild what a cache holds.
Measure with the existing tools (`tests_e2e/misura_primo_paint.py`, `misura_caricamento.py --scenarios`, `misura_macchine.py`) on synthetic files; build the site with `python3 tools/build_site.py` and delete `site/` after.

**Done means.** One PR on `claude/audit-c` adding, per finding group ordered by severity, a CODA row and `docs/coda/prompt/<ID>.md` for a Sonnet DEV chat (one area, one goal, one PR, evidence with file:line and numbers, a test that fails before and passes after, English only, guards not raised: compact `commands --json` < 33,000 B, docs <= 25,600 B, wasm caps). PR body: every hot spot above with its finding or "checked, fine", the small-findings table, the base SHA. `python3 tools/pre_pr.py` green; report one line.

**Out of scope.** Editing product code, tests or workflows; Rust engine (AUDIT-A); readers, wasm, CLI, app (AUDIT-B); launching chats or merging; restyling.

**Follow-ups.** Closing step of the brief: delete your row and this file (and `docs/coda/AUDIT.md` if no other AUDIT row remains); the new rows are the follow-ups.
