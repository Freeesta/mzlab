Read docs/coda/BRIEF.md.

# PEAK-TABLE-ONE-CALL: `peak table --auto` gives windows only, so one call is two

**Goal.** One `peak table --auto` call answers windows and the table (area, height, state).

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. `--auto` writes `{windows,log,groups,unmatched}` only; the agent then calls `--windows`. Its JSON has no `schema` key (`peak auto` has `peak-auto/1`; `peak auto-lr` now has `peak-auto-lr/1`: check).

**Read first.** `crates/mzlab-cli/src/manual_table_cmd.rs`; `docs/schemi/peak-auto-1.json`.

**Done means.** An opt-in flag (the bytes of `--auto` stay) adds the table to the answer; a `schema` key and a schema file with a drift test; catalog entry; `find_tests` row for "peak table in one call". `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
