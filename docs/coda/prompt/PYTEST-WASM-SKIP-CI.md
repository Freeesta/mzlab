Read docs/coda/BRIEF.md.

# PYTEST-WASM-SKIP-CI: a wasm leg that cannot run fails in CI

**Goal.** In CI a pytest wasm leg never skips: missing tools or a failed build are a failure. One shared helper replaces the copies of the skip condition.

**Why.** Audit C, tests that cannot fail, on origin/main `fef1f149`. The brief's rule is "a wasm leg fails in CI instead of skipping"; the good pattern is `tests/test_flowtab_union_wasm.py:16-19` (`skipif(not TOOLS and not CI)` plus a canary test). Against it:
- 35 files skip the whole module with `skipif(not all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node")))` and no CI guard (e.g. `tests/test_canali_wasm.py:17`, `test_msngrafo_wasm.py:14`, `test_xic_wasm.py:17`); three more use it as a decorator (`test_flowcal_curve_wasm.py:18`, `test_memoria_limite_wasm.py:15`, `test_guardie_memoria.py:31`). Run with `CI=true GITHUB_ACTIONS=true` and no wasm-bindgen: 148 skipped, 0 failed. Today `test.yml:150-181` installs the tools, so the hole opens the day a step is cached or made conditional.
- A failed build becomes a skip: `tests/conftest.py:27-43` (`except (CalledProcessError, OSError): return None`, then `pytest.skip`) silences `test_untarget*.py` and three tests of `test_fair.py`; `tests/test_proxy.py:22-28` does the same. `_IMPORT_TESTS` in `conftest.py` names `test_untarget_identity`, which does not exist.
- `tests/test_lettori_parita.py:23-30` (`need()`, reused by `test_mzml_secondo_parser.py:19-22`) fails only with `MZLAB_GOLDEN_STRICT=1`, which is set in `rust.yml` and `desktop.yml` but not in the pytest steps of `test.yml`.
- `tests/test_flow_determinismo.py:111-117` skips its wasm leg without `wasm32-wasip1`; `test.yml:151` adds only `wasm32-unknown-unknown`, and the path filter of `rust.yml:44` (the job that has the target) lists neither this test nor `tools/wasi_run.mjs`.
- `tests/test_valida_wasm.py:40-47`: `if cli:` guards both assertions, so an empty CLI output passes.

**Read first.** `docs/agenti/test.md`; `tests/cargo_util.py`; `tests/test_flowtab_union_wasm.py:1-30`; `.github/workflows/test.yml:140-185`. Find the files with `grep -ln 'shutil.which(x) for x in ("cargo", "wasm-bindgen", "node")' tests/*.py`.

**Done means.**
- One helper in `tests/cargo_util.py` (the mark and the canary) used by every wasm-leg file; no copy of the condition is left (a pytest guard counts the copies: 0).
- A `CalledProcessError` of cargo or wasm-bindgen propagates everywhere; a skip is only "tool not installed" and only outside CI.
- `need()` is strict when `GITHUB_ACTIONS` is set; the determinism test runs its wasm leg in a CI job on every PR that touches it (target added in `test.yml`, or both paths in the `rust.yml` filter); `test_valida_wasm.py` asserts the CLI output is not empty.
- Proof in the PR body: the suite with `GITHUB_ACTIONS=true` and wasm-bindgen hidden from `PATH` gives failures, not skips (148 skipped on `fef1f149`); the normal local run without tools still skips.
- No test skipped, disabled or quarantined; a test that turns red is fixed or reported with its log line.
- `docs/agenti/test.md` updated; `python3 tools/pre_pr.py` green.

**Out of scope.** The e2e scripts (row `E2E-SKIP-COUNTS-GREEN`); tests that need RDKit or private data.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
