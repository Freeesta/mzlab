Read docs/coda/BRIEF.md.

# CI-CACHE-PR-SAVES: pull requests fill the cache quota and every job starts cold

**Goal.** Only `main` writes the large Rust caches; a pull request restores them and hits. The `e2e changed files` job restores the cache its sibling saves.

**Why.** Audit C, CI jobs that rebuild what a cache holds, S3. Measured on the job logs of 100 green pull-request runs of 2026-11-30 (base `fef1f149`):
- `.github/workflows/rust.yml:118,121` (the same condition in every cargo job of the file) and `test.yml:255-258`: the save runs when `... || steps.mtime.outputs.record != 'true'`, that is on any pull request whose restore found no cache with a tree record. An evicted cache is such a miss, so evictions cause saves, and saves cause evictions (10 GB quota).
- 51 cache saves from those runs in about 5 hours, at least 37 GB: `pytest-wasm-v3-rest-a` 7 saves (14.2 GB), `rust-v3-...-lint` 11 (9.7 GB), `solo311` 11 (4.3 GB). A cache hit at 12:04 was a miss at 12:10 on the same pull request.
- Hit rate of a job's own cache: `rust` 4 of 20, `rust-core` 1 of 6, `rust-misc-b` 5 of 20, `sito-wasm-core` 16 of 29, `rest-a` 15 of 22. Cost of a miss (median job seconds, hit against miss): `sito-wasm-core` 93 / 862, browser shard 1 406 / 1072, `rest-a` 472 / 681.
- `sito-rust.yml:73-76` (and 148-151, 214-217; `pages.yml:47-50`, 120-123, 184-187) use the combined `actions/cache`, which saves the binaryen tarball from pull requests too.
- `rust.yml:95-97` and its siblings fall back to `rust-v3-<os>-`: 12 of 20 `rust` jobs downloaded another job's `target` (175-1967 MB), which `tools/ci_cargo_mtime.py` then rebuilds whole. The `lint` job has its own path list (`rust.yml:87-92`), so that fallback can never match it.
- `test.yml:463-472` (`e2e changed files`) restores `sito-e2e-...` with four paths; the only save (`test.yml:369-378`) has five (`~/.cargo/bin/wasm-bindgen.exe` too). The path list is part of the cache version: 0 hits in 18 runs, and the job builds the site cold (about 1213 of its 1244 s).

**Read first.** `docs/agenti/ci-fast.md` lines 55-70; `docs/agenti/ci-selection.md`; `tools/ci_cargo_mtime.py` (header); `tools/ci_cache_fresca.py`; the cache steps of `rust.yml`, `test.yml`, `sito-rust.yml`.

**Done means.**
- No pull request saves a cache with `target` in it; the binaryen cache is `restore` plus a save on `main` only; a job restores only keys of its own kind. If the first-run seeding the old clause gave is still needed, give it another way (a `workflow_dispatch` or the nightly run), and say which.
- The restore of `e2e changed files` has the same path list as the save.
- New pytest over the workflow files: every `actions/cache/save` step with `target` in its paths has `github.ref == 'refs/heads/main'` in its `if:`; no combined `actions/cache@` step; steps that share a key prefix have identical `path:` lists. It fails on `fef1f149` on all three counts.
- Proof in the PR body: after the merge, from the logs of the next pull-request runs, the hit rate of `rust`, `sito-wasm-core`, `rest-a` and `e2e changed files`, and the count of saves (expected 0).
- `docs/agenti/ci-fast.md` updated; `python3 tools/pre_pr.py` green. No step made conditional on a cache hit, no test skipped.

**Out of scope.** Tools compiled in CI (row `CI-REBUILDS`), path filters (row `CI-FILTER-HOLES`), `desktop.yml`.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
