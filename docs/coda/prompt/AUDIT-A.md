Read docs/coda/BRIEF.md.

# AUDIT-A: Audit the Rust engine for bugs and bottlenecks

**Goal.** Find the real bugs and performance bottlenecks of the Rust engine and turn each group into a ready CODA row plus a DEV prompt. You write findings and prompts only; you edit no product code.

**Why.** Every result of the site, the app and the CLI comes from this engine: one wrong number reaches every report, and one slow loop slows all three faces.

**Read first.** `docs/coda/AUDIT.md` (method, evidence, output format, stopping rule: follow it exactly). Then `grep -n 'flow\|kinetic\|calib\|export\|attributio\|interp\|memory' docs/agenti/INDICE.md` and only the matching area files; `python3 tools/indice.py`, then grep `docs/agenti/mappa.md`; `docs/agenti/optimizations-tried.md`.

**Scope.** `crates/mzlab-core` (flow, `flow::sched`, estimates, budget, specsum, idx read), `crates/mzlab-feat` (detection, alignment, union, groups, ionnet, attributio, interp, classes, kinetics, calibration, stats), `crates/mzlab-picchi`, `crates/mzlab-target`, `crates/mzlab-ops`, `crates/mzlab-chem`, `crates/mzlab-mol`, `crates/mzlab-lib`: Flow steps, models (fits, curves, kinetics), exports (CSV, mzTab, report).
Hot spots to check one by one: peak detection and integration loops; alignment and RT warp (pairwise or quadratic matching); feature x file matrices; isotope and adduct grouping; kinetics and curve fits (convergence, NaN, singular matrices, weights); sorting with `partial_cmp().unwrap()`; RT/m/z window bounds and ppm vs Da; clones of scan or feature vectors; exports that build the whole output in one `String`; determinism (HashMap order reaching output bytes, which breaks parity).
Measure on synthetic files of 50k-500k scans (`MzmlWriter` as in `crates/mzlab-feat/tests/lr_fullscan.rs`); `cargo bench` or a timed CLI run, with peak RSS (`/usr/bin/time -v`).

**Done means.** One PR on `claude/audit-a` adding, per finding group ordered by severity, a CODA row and `docs/coda/prompt/<ID>.md` for a Sonnet DEV chat (one area, one goal, one PR, evidence with file:line and numbers, a test that fails before and passes after, English only, guards not raised: compact `commands --json` < 33,000 B, docs <= 25,600 B, wasm caps). PR body: every hot spot above with its finding or "checked, fine", the small-findings table, the base SHA. `python3 tools/pre_pr.py` green; report one line.

**Out of scope.** Editing product code or tests; readers, wasm bindings, CLI and app plumbing (AUDIT-B); web JS, Python, CI (AUDIT-C); launching chats or merging; new features.

**Follow-ups.** Closing step of the brief: delete your row and this file (and `docs/coda/AUDIT.md` if no other AUDIT row remains); the new rows are the follow-ups.
