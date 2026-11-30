# Shared method of the AUDIT-* rows

Read by the three audit chats (AUDIT-A engine, AUDIT-B readers/wasm/CLI/app, AUDIT-C web/Python/tests/CI). The last audit row to close deletes this file in its PR.

## Why
mzLab runs on lab PCs, laptops and phones with files of hundreds of MB. A wrong number in a feature table or report is worse than a crash; a minute of waiting or an out-of-memory tab loses the user. The audit finds real bugs and real bottlenecks and turns each into a ready task, so that DEV chats fix them one per PR.

## Hard limits
- **You edit no product code**: nothing under `crates/`, `mzlab/`, `tools/` (except running them), `tests/`, `tests_e2e/`, `.github/`. Your PR adds only `docs/coda/` rows and prompt files (and an optional `docs/agenti/` summary, below).
- You launch no chat, merge nothing, open one PR only. You may build, run tests, benches and throwaway scripts in the scratchpad.
- No real data: synthetic files only (`tools/dati_sintetici.py`, `MzmlWriter`). Never quote a private name or number.
- Every rule of `CLAUDE.md` and `docs/coda/BRIEF.md` binds the tasks you write (parity site = app = CLI, all logic in Rust, English only, never skip a test, the user decides).

## Method
1. Read narrowly: `grep -n '<word>' docs/agenti/INDICE.md`, then only that area file; `python3 tools/indice.py`, then grep `docs/agenti/mappa.md`. Never read `mzlab/web/vendor/`, `mzlab/web/elements.js`, `mzlab/web/esempi/`, `site/`.
2. Before calling something new, read `docs/agenti/optimizations-tried.md` and the `measurements-*.md` of your area: a discarded attempt is not a finding unless you show why the earlier measurement no longer holds. Check open PRs and CODA rows so you do not duplicate a task.
3. Hunt where the cost is: hot loops over scans, points or features; quadratic loops (nested scans x features, `Vec::contains`/`find` in a loop, repeated sort, string building in loops); needless `clone`/`to_vec`/`collect` of large buffers; whole-file reads where streaming exists; blocking I/O on the main or UI thread; memory peaks (two copies of a file, `Vec<u8>` of a whole output across the wasm boundary, see `docs/agenti/memory.md`); wasm size against `docs/agenti/wasm-caps.md`.
4. Hunt bugs where errors hide: integer overflow and `as` casts on offsets above 4 GB, `unwrap`/`expect` reachable from input, off-by-one in RT/m/z windows, NaN in sorts and comparisons, float equality, unit mixups (s/min, Da/ppm), polarity or MS level ignored, silent fallbacks that hide a choice from the user, divergence between the wasm, native and CLI paths.
5. Measure or reason: a bottleneck needs a number (time, peak RSS, bytes, allocations) on a synthetic file of stated size, before and expected after. A bug needs a reproduction (command, input, wrong vs expected output) or a precise argument from the code when a reproduction is too costly (say so).

## Evidence per finding
`file:line` (on the `origin/main` SHA you name), what is wrong, reproduction or reasoning, severity (S1 wrong result or lost data, S2 crash or hang on valid input, S3 bottleneck >= 2x or >= 100 MB, S4 smaller), expected gain for a bottleneck, the test that fails today and will pass after the fix.

## Output (your one PR)
- Group findings that one DEV PR can fix (one area, one goal). For each group: one row in `docs/coda/CODA.md`, inserted by severity among the existing rows (S1 and S2 with the correctness rows at the top, S3 and S4 after them), `needs first` `-` unless it depends on another new row, and `docs/coda/prompt/<ID>.md` that passes `python3 tools/controlla_coda.py` (BRIEF first line, the five sections, <= 3,500 B, id <= 24 characters).
- Each DEV prompt is for a Sonnet chat: one area, one goal, one PR; the evidence (file:line, numbers); a test that fails before and passes after; English only; and the guards it must not raise: compact `commands --json` < 33,000 B, docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (the `rotte` module does not grow).
- Findings too small for a task go in a table in the PR body (file:line, severity, one line). Do not invent findings to fill a quota.
- A short `docs/agenti/` summary only if it fits an existing area file inside the INDICE rules (`python3 tools/controlla.py`); never a new file without its INDICE row.
- Your own closing step: delete your row and prompt file; delete this file if no other `AUDIT-*` row remains.

## Stop when
Every listed hot spot of your scope has been read and either has a finding or a one-line "checked, fine" in the PR body, or after 25 findings (keep the most severe). Then run `python3 tools/pre_pr.py`, push, open the PR ready for review and report in one line: PR number, head SHA, CI status, count of findings by severity.
