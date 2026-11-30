Read docs/coda/BRIEF.md.

# APP-CONV-PARTIAL: The app keeps the good samples of a partly failed conversion

**Goal.** The desktop conversion queue reads the per-file state of the `convert/1` report instead of the exit code, so one unreadable sample does not withhold the others.

**Why.** Today a dataset with one bad sample is marked failed as a whole: the converted mzML of the good samples cannot be saved or sent to Flow.

**Read first.** `docs/agenti/cli-convert.md` (exit codes, `convert/1`); `crates/mzlab-desktop/src/conv_queue.rs`, `conv_queue_tests.rs`; `crates/mzlab-cli/src/convert_report.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Read in the code, not run.
- `crates/mzlab-desktop/src/conv_queue.rs:338`: only exit 0 and 3 of `mzlab_cli::convert::run` count as success; exit 1 ("a file failed, the others are written", `file convert --help`) marks the dataset `Failed`.
- Exit 3 means two things: "plan not valid" (`crates/mzlab-cli/src/convert.rs:332,356,477`) and "written with scans missing" (`convert_report.rs:375`); the app takes every 3 as success. The header comment at `convert.rs:3` disagrees with the help text.
- `conv_queue.rs:417`: `catch_unwind` cannot catch anything under `panic = "abort"` (root `Cargo.toml:14`).
- `rpc_nat.rs:127`, `rpc_msn.rs:109-115`: an error mid-write leaves the partial `mzlab-<pid>-*.mzML` in the temp folder.

**Done means.** 1. The queue takes each sample's outcome from the report (`items`: output or error with cause); the page shows the cause per sample. 2. Tests that fail today in `conv_queue_tests.rs`: a two-sample dataset with one unreadable sample: `conv_ready` of the good one is `Some`, the bad one carries its cause; a "plan not valid" 3 is a failure. 3. The dead `catch_unwind` goes, with a line saying why; the temp mzML is removed on error (a guard that deletes on drop) with a test. 4. Changing what exit 3 means is a contract change: do not; fix the comment. 5. The site converts through the readers modules, not this queue: state it in the PR body. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** Folder scanning (CONVERT-FOLDER-MZML); repeated hashing (CONVERT-DATASET-HASH).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
