Read docs/coda/BRIEF.md.

# PARAM-OPTIMIZE: try parameter variants and score the tables

**Goal.** `mzlab-cli estimate FILE... --optimize [--files N] [--budget DURATION]`: start from the measured values of `estimate/1`, run detection (and alignment) on a subset of files for a small grid around them (floor, min_height, ppm or Da, width), score each table and print every trial with its score; the best trial as `--set` lines. The user picks; nothing is applied.

**Why.** `estimate` measures; it does not check which values give the best table. mzmine 4.11 added automatic optimisation in its wizard. The owner is a chemist: a ranked list with evidence beats guessing parameters.

**Read first.** `docs/agenti/estimate.md`, `crates/mzlab-cli/src/estimate_cmd.rs`, `docs/agenti/llm-params.md`, `docs/agenti/mzfeat-lr.md`, `docs/agenti/cli-catalog.md`.

**Scope.**
- Score components, each printed: peaks with a good shape (existing shape gates), isotope pairs consistent with averagine (`isotopes.rs`), replicate or QC CV, rows found in a blank, row count. Weights are `--set` parameters with printed defaults; no hidden single number.
- Deterministic: same files, same trials, same bytes; trials run in parallel with the same output for any worker count.
- Subset chosen by a stated rule (spread in time order, blanks and QC included), logged.
- Respect `--max-runtime` (CLI-MAX-RUNTIME): stop between trials, report the trials done.
- Schema `estimate-opt/1`; site: a "Try variants" button in the estimate panel using the same engine route (parity test).

**Done means.** Synthetic data where one floor is clearly right: it ranks first; schema and exit codes pinned; catalog guards untouched. `python3 tools/pre_pr.py` green. Split into engine PR and site PR if large.

**Out of scope.** Changing defaults from the result.

**Follow-ups.** Closing step of the brief.
