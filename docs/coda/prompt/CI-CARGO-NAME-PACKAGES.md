Read docs/coda/BRIEF.md.

# CI-CARGO-NAME-PACKAGES: the last 53 cargo tests name their packages

**Goal.** `tools/ci_pytest_aree.py` (PR of CI-CARGO-TESTS-BY-CRATE) reads the packages of 140 of the 193 tests that call cargo; the other 53 (list: `python3 -c "import sys; sys.path.insert(0,'tools'); import ci_pytest_aree as a; print([t.name for t in a.tests() if a.calls_cargo(t) and a.crate_dirs(t) is None])"`) use a non-literal call or name cargo without building. For each: make the call literal (a constant tuple of packages), or say why it must stay unknown (it walks the workspace, it runs `cargo test` on the whole tree). Then measure again how often a `prebuilt` group is skipped (`--group`).

**Read first.** `docs/agenti/ci-selection.md`, `tools/ci_pytest_aree.py`, `tests/cargo_util.py`.

**Done means.** The replay of the last two weeks shows the seconds saved and the prebuilt skips; `tests/test_ci_pytest_aree.py` green; no test loses coverage (a test left out must not build or read the changed crate).

**Out of scope.** Changing what a test checks.

**Follow-ups.** Closing step of the brief.
