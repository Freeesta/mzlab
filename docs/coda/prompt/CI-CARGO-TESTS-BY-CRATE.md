Read docs/coda/BRIEF.md.

# CI-CARGO-TESTS-BY-CRATE: fewer cargo tests per pull request

**Goal.** `tools/ci_pytest_aree.py` selects every cargo-calling test (183 files, about 6,000 s) for any Rust input. Map each test to the packages of its literal `cargo_util` calls (as `test_ci_prebuilt` already reads them), take the dependency closure from the manifests, and select a test only when a changed crate is in it; the same map tells each `prebuilt` group whether a selected test needs it.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A replay on the commits of two weeks shows the seconds saved; a test proves that every test with a non-literal build stays selected; pull requests only, main still runs everything. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
