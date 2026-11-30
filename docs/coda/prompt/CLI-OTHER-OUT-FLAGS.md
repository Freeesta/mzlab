Read docs/coda/BRIEF.md.

# CLI-OTHER-OUT-FLAGS: the other output flags can never overwrite an input

**Goal.** `--report`, `--notes`, `--emit-set` and `--full` of `mzlab-cli` get the same refusal as `--out` (an input, a member of an input dataset, a symlink to one), and their files are written whole or not at all.

**Why.** `crates/mzlab-cli/src/out_guard.rs` guards `--out` only; `features FILE --report FILE` or `estimate FILE --emit-set FILE` still write over the data file.

**Read first.** `crates/mzlab-cli/src/out_guard.rs`, `emit.rs` (`write_whole`); the writers of `features` (`--report`, `--notes`), `estimate` (`--emit-set`) and `raw scan` (`--full`, a folder).

**Evidence.** Re-check every line before coding.
- `out_guard::check` reads `--out` and `--out=` only.
- `std::fs::write` is still called directly for the files of these flags (grep `fs::write` under `crates/mzlab-cli/src`).

**Done means.** 1. One list of the output flags in `out_guard.rs`, one refusal with its own `err.cli.out.*` key and lang text, exit 2, nothing written. 2. Each file goes through `write_whole`. 3. Tests as in `out_guard_tests.rs`: the SHA-256 of the input is unchanged for each flag. 4. Guards not raised: compact `commands --json`, docs, `.wasm` caps.

**Out of scope.** `file convert --out` (CONVERT-FOLDER-MZML); the cache folder.

**Follow-ups.** Closing step of the brief: delete your row and this file.
