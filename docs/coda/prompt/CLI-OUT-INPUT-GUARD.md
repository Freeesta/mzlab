Read docs/coda/BRIEF.md.

# CLI-OUT-INPUT-GUARD: `--out` can never overwrite an input

**Goal.** No `mzlab-cli` command writes its output over one of its inputs, and an output file is written whole or not at all.

**Why.** Today `--out` equal to the input replaces the data file with the answer, exit 0: lost data for a user or an agent that reuses a path.

**Read first.** `docs/agenti/cli-agenti.md` (exit codes, stdout/stderr); `crates/mzlab-cli/src/emit.rs`, `extract.rs`, `exit.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-cli/src/emit.rs:15`: `std::fs::write(p, t)` with no check and no temp file; `extract.rs:231` the same.
- Reproduced (release CLI): `mzlab-cli trace xic F.mzML --mz 300 --da 0.5 --out F.mzML` exits 0 and the 9,123 B mzML is now a 323 B `trace/1` JSON (a 2.7 MB file likewise). Same with `features F --out F` and `spectrum list F --out F`.
- `--out -` writes a file literally named `-`.

**Done means.** 1. One guard where `--out` is resolved, for every command: the canonical output path equal to an input, or to a member of an input dataset (`.wiff.scan`, a file inside a `.D`/`.d`/`.raw` folder), is a usage refusal with its own `err.*` key and lang text, exit code pinned in a test; nothing is written. 2. Files go through a temp file in the same folder and a rename, so a failed write leaves no cut file. 3. `--out -` either means stdout (documented in the help) or is refused; say which. 4. Tests that fail today: for `trace xic`, `features` and `spectrum list`, `--out` equal to the input exits non-zero and the SHA-256 of the input is unchanged; a symlink to the input is refused too. 5. This is the CLI's own flag (site and app have no `--out`): say so in the PR body. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** `file convert --out` equal to its input folder (CONVERT-FOLDER-MZML); the cache folder.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
