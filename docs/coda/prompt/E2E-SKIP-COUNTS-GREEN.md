Read docs/coda/BRIEF.md.

# E2E-SKIP-COUNTS-GREEN: an e2e script that skips is reported, and red in CI

**Goal.** An e2e script that did not run its checks is never counted as passed: `tools/verifica.py` reports it as SKIP, and in CI a SKIP outside a short documented list fails the round.

**Why.** Audit C, tests that cannot fail, on origin/main `fef1f149`:
- `tools/verifica.py:286-299` `judge()` fails a script only on `FAIL`, `Traceback`, `AssertionError`, `TimeoutError`, `TIMEOUT`, a browser error or a non-zero exit. A script that prints `SKIP ...` and exits 0 is OK.
- 49 scripts of `tests_e2e/` do exactly that when cargo or wasm-bindgen is missing (`grep -c 'SKIP cargo and wasm-bindgen' tests_e2e/*.py`; e.g. `e2e_flow_web.py:17`, `e2e_attributio.py:20`); only `e2e_flow_dig_lr.py:17` fails when `CI` is set. `docs/agenti/test.md:30` lists six of them.
- The nightly full round runs `verifica.py --site-ready` (`.github/workflows/notte.yml:314`), which does not install wasm-bindgen; the job installs it at lines 322-323, after the round. It is present before only if the `sito-e2e-*` cache restored it (lines 271-281): on a cache miss the site-against-CLI parity scripts are green without running.
- `tools/verifica.py:354-355`: when the browser cannot start, every e2e is dropped and the exit code is 0 (`tools/pre_pr.py` already turns this into exit 2; the CI steps call `verifica.py` directly).
- `tools/verifica.py:160-193, 469-471`: a known red (`tools/noti_rossi.txt`) is matched by test name only, on every browser (`docs/agenti/test.md:10` says Chromium only), and the three-round green streak lives in `.verifica/`, which CI uploads but never restores.

**Read first.** `docs/agenti/test.md` (levels, known reds); `tools/verifica.py` lines 130-195, 280-300, 350-360, 460-475; `.github/workflows/notte.yml` lines 265-330; `tests/test_verifica_budget.py` as the model of a unit test of this tool.

**Done means.**
- `judge()` (or its caller) gives three states. Output whose verdict line starts with `SKIP` is SKIP, shown in the report with its reason and counted apart.
- With `GITHUB_ACTIONS` set, a SKIP fails the run unless the script is in a short allow-list kept next to `noti_rossi.txt`, one reason per line (private data, `.dam` files). "No browser" fails the run in CI.
- `notte.yml`: wasm-bindgen is installed before the round (move the step); no step is made conditional.
- A known red is matched by name and recorded first failure line, on the browser the list names; a different failure of the same script is red. Either the green streak is restored in CI or the doc stops claiming it.
- New pytest (unit, no browser): `judge()` on the strings `SKIP cargo and wasm-bindgen are needed`, `('step','FAIL x')`, a clean run, exit code 1; the CI-mode SKIP rule; the known-red match. It fails on `fef1f149`.
- No test is skipped, disabled or quarantined to get green: a script that turns red is fixed or reported in the PR body with its log line.
- `docs/agenti/test.md` updated; `python3 tools/pre_pr.py` green.

**Out of scope.** The pytest legs (row `PYTEST-WASM-SKIP-CI`); the scripts' own checks; CI caches (`CI-CACHE-PR-SAVES`, in row `AUDIT-C-LOW`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
