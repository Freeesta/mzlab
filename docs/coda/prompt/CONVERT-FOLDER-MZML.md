Read docs/coda/BRIEF.md.

# CONVERT-FOLDER-MZML: A plain mzML in an input folder does not fail the conversion

**Goal.** `mzlab-cli file convert FOLDER` skips, with a note, the mzML files it finds while walking a folder (its own earlier outputs included), and the dry run says the same as the real run.

**Why.** One mzML beside the vendor files makes the run exit 1 after reading it twice, while `--dry-run` promised it would be written.

**Read first.** `docs/agenti/cli-convert.md`; `crates/mzlab-cli/src/convert.rs`, `convert_dry.rs`, `convert_entries.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Reproduced on the release CLI.
- `crates/mzlab-cli/src/convert.rs:121-141` (`scan`) takes every `.mzML` of an input folder, against the comment at `:407` that says it is handled.
- `mzlab-cli file convert DIR --out OUT` with a 208 MB synthetic mzML in `DIR`: 406 MB read, then "File type not accepted: a.mzML. Accepted: .mzML, ..." and exit 1.
- `--dry-run` on the same folder: "1 mzML would be written (no reader)", exit 0.
- Naming the file itself gives the right answer: `err.file.alreadyMzml`, exit 4.
- With `--out` equal to (or inside) the input folder, a second run would meet its own outputs the same way (read in `scan`, not run).

**Done means.** 1. A plain mzML met inside a folder is skipped: a `note:` line on stderr and an item of `convert/1` with the reason; the run converts the rest and exits 0. An mzML named directly keeps exit 4. 2. The `--out` folder and its `.convert` cache are never walked as input. 3. Tests that fail today: a folder with one synthetic vendor dataset and one mzML exits 0 and writes one mzML; the dry run lists the same items as the real run; a second run into `--out` inside the input converts nothing new. 4. The app's queue enters at the same function (`crates/mzlab-desktop/src/conv_queue.rs:336`): add its case; the site picks files, not folders: state it. 5. `convert/1` schema regenerated with its tool if an item shape is added. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** Converting mzML to mzML; hashing (CONVERT-DATASET-HASH).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
