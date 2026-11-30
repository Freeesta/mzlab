Read docs/coda/BRIEF.md.

# CI-FILTER-HOLES: required checks go green without running on files they depend on

**Goal.** A pull request that changes an input of the Rust tests, of the site build or of a pytest file runs that check; the path filters are derived from the code, not typed by hand.

**Why.** Audit C, tests that cannot fail, on origin/main `fef1f149`:
- `.github/workflows/rust.yml:44`: `rust=true` only for `crates/`, `vendor/`, `Cargo.*`, the toolchain and a few tools. 91 `include_str!` / `include_bytes!` paths point outside `crates/` (`crates/mzlab-cli/src/error_text.rs:4-14`: `mzlab/web/lang/en/errors-*.js`; `crates/mzlab-feat/tests/analysis.rs:15`: `tests/dati/anal_golden.json`), and 183 Rust files read `tests/golden`, `tests/dati` or `tests/data`. A diff of only `tests/golden/feat/cinetica_v1.json`, `mzlab/web/lang/en/errors-flow.js` or `tests/dati/anal_golden.json` gives `rust=false`; `rust-ok` (`rust.yml:618-628`) accepts all-skipped, also on the push to `main` that the deploy gate reads.
- The `tests/golden/` entry of the `core` filter (`rust.yml:50`) is dead: `rust-core` needs `rust == 'true'` too (`rust.yml:393`). `docs/agenti/ci-fast.md:31` says it runs.
- `.github/workflows/sito-rust.yml:56`: `run=false` for `tools/moduli/*.toml` (features and size cap of every module), `tools/moduli.py`, `tools/cargo_wasm.sh`, `tools/prepara_sito.py`, `rust-toolchain.toml`, `vendor/`, `.cargo/`, `docs/schemi/` (copied into the site by `tools/build_site.py`).
- `tools/ci_pytest_aree.py:71-73` reads the areas of a test from its own text only. `left_out(['TP_Mine/js/32_pipeline_form.js'])` drops 124 files, among them `tests/test_estimate_nominal_wasm.py`, whose helper `tests/nominal_hint_node.js:6` loads exactly that file (the only test of `nominalHint`).
- `rust.yml:44,50,57,65` and `sito-rust.yml:56` use `git diff --name-only` with rename detection; `tools/ci_pytest_doppi.py` and `ci_pytest_aree.py` use `--no-renames`. A file moved out of `crates/` gives `rust=false` while the pytest side drops its three duplicate tests: they run nowhere.

**Read first.** `docs/agenti/ci-selection.md`; `docs/agenti/ci-fast.md` lines 25-35; `tools/ci_pytest_aree.py` (90 lines); `tools/ci_pytest_doppi.py`; `rust.yml` lines 30-70; `sito-rust.yml` lines 40-60; `tests/test_ci_pytest_aree.py`.

**Done means.**
- The Rust filter also matches every file the crates embed or read from `tests/` (reuse `embedded()` and `RUST_INPUTS` of `ci_pytest_aree.py` in one small tool the `changes` job calls; `ci_pytest_doppi.py` reads the same rule). The dead `core` entry works or is removed, and the doc agrees.
- The site filter matches every `tools/` script the `sito-wasm-*` and `sito-e2e` steps call, `tools/moduli/`, the toolchain files and `docs/schemi/`.
- `ci_pytest_aree.py` also collects the areas of the helpers a test names (`tests/*_node.*js`, imported `tests/` and `tools/` modules).
- All five `git diff` lines use `--no-renames`.
- New pytest: every path of `embedded()` and every `tests/...` path read under `crates/` gives `rust=true`; the listed site inputs give `run=true`; the `nominalHint` case is selected. Each fails on `fef1f149`.
- `python3 tools/pre_pr.py` green. No job made optional, no test skipped.

**Out of scope.** Caches (row `CI-CACHE-PR-SAVES`), skipped e2e scripts (row `E2E-SKIP-COUNTS-GREEN`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
