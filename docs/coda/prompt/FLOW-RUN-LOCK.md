Read docs/coda/BRIEF.md.

# FLOW-RUN-LOCK: Two `flow run` on one `--out` folder corrupt the run and the cache

**Goal.** A run folder has one writer at a time and a cached output is reused only when its bytes are the ones the key was made for: two runs on one `--out` never end with exit 0 and a wrong table.

**Why.** S1: an agent that fans out runs (two `--set` values, a retry while the first still runs) gets a mixed folder, and the next sequential run reuses the damage with every step `cached` or `ok`.

**Read first.** `docs/agenti/cli-agenti.md` (run folder, cache); `crates/mzlab-cli/src/flow_cache.rs` (`open` :87, `key` :102, `take` :129, `put` :168, `save` :196, `std::fs::write` :214); `flow_run.rs`, `flow_live.rs`.

**Evidence.** Audit of the CLI as an agent on `origin/main` 5c74fbf, `cli` profile, 6 synthetic HR mzML (164 MB); plan `index.mzidx` -> `features.detect@2` -> `features.align` -> `features.gapfill`; re-check before coding.
- Two identical runs at once on one `--out`: both exit 1, `err.run.data` "failed det; not run ali, gap", step error `{"error_key":"error.badIndex","params":{}}` (a half-written `.mzidx` of the other run is read).
- Two runs at once with `--set det.min_height=500000` and `=2000000`: in 3 of 8 trials both exit 0; the folder holds `det-*.mzfeatf` of both runs, `prov.json` lists SHA-256 that differ from 3 to 6 files on disk, `plan.json` is of one run and the `flowrun/1` of the other names files that no longer exist.
- After such a race, a sequential `flow run ... --set det.min_height=500000` exits 0 with `idx` cached, `det` ok, `ali` cached, `gap` cached and a `gap.mzfeat` of 1353 or 1326 rows; a clean folder gives 1361 (2 of 10 trials).
- Nothing locks the folder; `take` trusts the index entry without checking that the inputs on disk are the ones of the key; outputs and `cache/index.json` are written in place.

**Done means.**
1. A process test that starts two runs on one `--out` (same plan, and two `--set` values) and fails today: the second run is refused with one `error/1` (a code of the table, the owner of the lock named in `hint`) or waits, and the choice is logged; no run ends with exit 0 and outputs that differ from a clean run.
2. The lock is released on exit, on a signal and on a crash (a stale lock is told from a live one, and the message says how).
3. Each output, `plan.json`, `prov.json`, `report.json` and `cache/index.json` is written whole (temporary name, then rename).
4. A cached output is reused only if the SHA-256 of what is on disk is the one recorded; otherwise the step runs again and says so.
5. `--dry-run` takes no lock and writes nothing. The site (OPFS) has the same rule for a run folder, with a parity test, or the technical limit is stated in the PR body.
6. `docs/agenti/cli-agenti.md` says what a second run on the same folder gets. Timing of a cached rerun before and after in the PR body (0.06 s today on the two-step chain).

**Out of scope.** Keeping the finished steps of a cancelled run (AUDIT-CLI-LOW, item 1); `flow record` roles (FLOW-RECORD-ROLES).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
