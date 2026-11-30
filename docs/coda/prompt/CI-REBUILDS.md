Read docs/coda/BRIEF.md.

# CI-REBUILDS: CI compiles tools and crates it already has

**Goal.** A warm pull-request run compiles only the crates the diff changed: no tool built from source, no second build of the same crates in one job.

**Why.** Audit C, slow CI jobs, S3. From the job logs of 100 green pull-request runs of 2026-11-30 (base `fef1f149`):
- Tools from source. `cargo install wasm-bindgen-cli` (`rust.yml:235`, `sito-rust.yml:103,178,244`, `test.yml:180`, `pages.yml:80,153,217`, `desktop.yml:55,146`, `tools/prepara_sito.py:96`) compiled 76 times, 70-93 s each; `tauri-cli` (`desktop.yml:159`) in 8 of 8 desktop builds, median 303 s; `cargo-machete` (`rust.yml:107`) in 11 of 20 lint jobs. Total 9665 runner-seconds: the binaries live only inside the large `target` caches, often missed.
- Two cargo setups in one target directory. `tools/prepara_sito.py:92,100` run plain `cargo build --target wasm32-unknown-unknown`; line 103 runs `tools/build_lettori_wasm.sh`, which goes through `tools/cargo_wasm.sh` (`RUSTC_BOOTSTRAP=1`). On every cache hit both browser shards compile `proc-macro2` twice and 24-37 `mzlab-*` crates, also with no Rust diff (85-112 s per reader family); `sito-wasm-core`, all through `cargo_wasm.sh`, compiles nothing on a hit.
- `test.yml:58-68`: the three `prebuilt` jobs restore the `pytest-wasm-v3-rest-a` cache (2.2 GB) and save none. Native one: 724 s with a hit, 782 s with a miss, 755 s of build with no Rust diff. Likely cause, to confirm first: the shard that saves that cache installs the prebuilt files (`tools/ci_prebuilt.py`) and never compiles those crates. They gate the required `pytest` check.
- `test.yml:383-387` (`tools/build_misura_ci.sh`, browser shard 2): five modules rebuilt with wasm-opt on every run, median 193 s; `sito-wasm-feat-a/b` build the same modules.

**Read first.** `docs/agenti/ci-fast.md`; `docs/agenti/ci-selection.md`; `docs/agenti/optimizations-tried.md` (do not retry a discarded idea without a new measurement); `tools/prepara_sito.py`; `tools/cargo_wasm.sh`; `tools/wasm_opt.sh` (the pinned, SHA-256 checked download to copy); `tools/ci_prebuilt.py`.

**Done means.**
- The three tools come as pinned release binaries checked by SHA-256, or from a small cache keyed on the version alone; one shared script for every workflow. A guard test fails on a new `cargo install` in a workflow outside a short allow-list.
- `prepara_sito.py` builds its `.wasm` through `tools/cargo_wasm.sh`; the bytes of the site modules are the same as before (SHA-256 in the PR body). A guard test (as `tests/test_guardie_regole.py`) forbids a plain `cargo build --target wasm32-unknown-unknown` in tools and workflows.
- The `prebuilt` jobs restore a cache that holds their crates (saved on `main`), or the PR body shows why that is impossible.
- The size step takes its modules from the artifacts of `sito-rust`, or the PR body says why not.
- Proof in the PR body: median seconds before and after of browser shards 1 and 2, `prebuilt (native)` and desktop build, from the logs of at least five runs.
- `docs/agenti/ci-fast.md` updated; `python3 tools/pre_pr.py` green; no test skipped.

**Out of scope.** Who saves caches (row `CI-CACHE-PR-SAVES`); path filters (row `CI-FILTER-HOLES`); the 584 s wait of `sito-e2e` in `tools/ci_attendi_job.py` (a documented choice).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
