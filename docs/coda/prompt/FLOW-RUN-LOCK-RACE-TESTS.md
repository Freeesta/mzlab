Read docs/coda/BRIEF.md.

# FLOW-RUN-LOCK-RACE-TESTS: pin the two-`--set` race and the killed-run lock with process tests

**Goal.** Two process tests that fail if the one-writer rule of a run folder is lost: two `flow run` on one `--out` with different `--set` values, and a run killed by a signal.

**Why.** The lock, whole-file writes and the SHA-256 check on reuse are on `main` (#3900, #3921, #3955). Their tests cover two identical runs (`flow_out::lock::tests`) and a stale note; the original audit also hit two `--set` values in 3 of 8 trials, and a signal or crash must free the lock.

**Read first.** `crates/mzlab-cli/src/flow_lock.rs` and `flow_lock_tests.rs` (fixture, `flow_run`, `folder`); `docs/agenti/cli-agenti.md` (run folder).

**Done means.**
1. Test: two concurrent runs of one plan on one `--out` with `--set det.min_height=A` and `=B`; each ends exit 0 or 6, at least one exit 0, and the folder equals a clean run of the run that won (files and SHA-256 in `prov.json`).
2. Test: a real child process (`mzlab-cli flow run`) killed with SIGKILL and with SIGTERM mid-run; the next run takes the folder, says whether a note was left, and ends with the files of a clean run.
3. After the race, a sequential rerun reuses nothing whose bytes differ from its recorded SHA-256 (it says so on stderr).
4. No product code change unless a test finds a real bug; then fix the cause. Itemise every test in the PR body.

**Out of scope.** Keeping finished steps of a cancelled run (the cancel-keeps task (done)); `flow record` roles.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
