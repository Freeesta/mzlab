Read docs/coda/BRIEF.md.

# CONVERT-DRYRUN-TRUTH: `file convert --dry-run` says 6 mzML for a folder where 2 fail

**Goal.** `file convert --dry-run` predicts the real run: the same items, keys and path form.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. A folder with an unreadable `.raw` and a `.wiff` without `.wiff.scan`: dry run says 6 written, exit 0; real run fails 2, exit 1. Dry items have `sample_id`, `reader`, `input_bytes` and relative paths; real ones absolute paths and no `sample_id`. `params.message` of `error/1` is joined stderr; "Not in the file: Log" repeats per sample.

**Read first.** `docs/agenti/cli-convert.md`; `crates/mzlab-cli/src/convert.rs`, `convert_dry.rs`; `convert_scan.rs` (mzML of a folder is now left aside).

**Done means.** The dry run names the files that will fail and why; one item shape and one path form in both; `params.message` is structured, not joined stderr; the repeated note is said once; `convert/1` schema regenerated if a key is added; tests for each. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
