Read docs/coda/BRIEF.md.

# VERSION-FREE-FIXTURES: a version bump touches only the version files

**Goal.** Raising the version (`X.Y.Z`) changes `Cargo.toml`, `crates/mzlab-desktop/tauri.conf.json`, `CITATION.cff` (and the files `tools/versione.py` already lists) and nothing else: no test fixture, golden file or hash in a test has to be regenerated.

**Why.** Today a bump forces `MZLAB_UPDATE_*` regenerations: `.mzfeat` fixtures under `crates/mzlab-feat/tests/data/`, hashes in CLI tests, `thermo_synthetic_hr` `METHOD_SHA256`, `compare_lr.json`, the `msngrafo_*.json` e2e fixtures, `TP_Mine/data/cancello.json`. This friction keeps releases rare (owner decision, 8 Dec 2026: weekly releases).

**Read first.** `docs/agenti/release.md` (single version), `tools/versione.py`, `tests/test_versione.py`, `crates/mzlab-core/src/cite.rs`; then `git grep -n "1\.0\.1"` (the current version) outside `CHANGELOG.md`, `docs/release/` and the lock files to list every place.

**Scope.**
- For each place, choose the smallest fix and log it in the PR body: (a) the test compares with the version field normalised (one shared helper per language, e.g. replace the writer's version with a `{VERSION}` placeholder before comparing; the placeholder is filled from `cite::VERSION` / `tools/versione.py`, never hard-coded); (b) the fixture stores the placeholder and the loader fills it; (c) a hash is taken over the bytes with the version field normalised.
- Saved formats keep writing the real version: only the tests change, output bytes do not.
- A test `tests/test_bump_rehearsal.py`: copies the repo files that hold the version into a temp tree, writes a fake `9.9.9` in the version files only, and runs the fixture-comparing tests it can reach in-process (or asserts by grep that no fixture outside the allow-list contains the current version string). Keep it fast (pytest job).
- Doc line in `docs/agenti/release.md`: "a bump touches only these files".

**Done means.** A local bump to a fake version with only the version files changed passes `python3 tools/pre_pr.py` and the Rust tests that used to need `MZLAB_UPDATE_*` (state in the PR body which ones you ran). No output byte of mzLab changes. List every test and fixture changed in the PR body.

**Out of scope.** Changing the version number itself; the release workflow.

**Follow-ups.** Closing step of the brief. Unblocks RELEASE-WEEKLY.
