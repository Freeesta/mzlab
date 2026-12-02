Read docs/coda/BRIEF.md.

# CONVERT-REPORT-SAMPLE-ID: A failed `convert/1` item names its sample

**Goal.** Each `items` entry of `convert/1` that failed carries the sample it belongs to, so the app queue pairs a cause with its sample without a guess.

**Why.** A failed item holds `input` (the dataset), `error` and `cause`; a dataset of several samples gives the same `input` for each. The app queue (`conv_queue.rs`, `cause_of`) pairs the causes to the samples with no file by order.

**Read first.** `crates/mzlab-cli/src/convert_report.rs` (`report`, `Item::Failed`); `docs/agenti/cli-convert.md`; `crates/mzlab-desktop/src/conv_queue.rs`.

**Done means.** 1. The failed item gets the plan label (`NAME@ID`) as an added key; the schema, docs and catalog are regenerated. 2. `cause_of` reads it instead of pairing by order. 3. Test with a dataset of two samples, one unreadable. Guards: compact `commands --json` has 12 B of room; do not raise any.

**Out of scope.** Changing what exit 3 means.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
