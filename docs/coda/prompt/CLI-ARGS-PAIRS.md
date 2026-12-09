Read docs/coda/BRIEF.md.

# CLI-ARGS-PAIRS: one argument reader for three pairs of commands

**Goal.** Small duplicates noted on 8 December: the argument reading of `channels_cmd.rs`/`method_cmd.rs`, `table_slots_cmd.rs`/`table_kinetics_cmd.rs`, `mol_biot_cmd.rs`/`mol_parent_cmd.rs`. Share each pair's reading in one helper, same help, errors and bytes.

**Read first.** the six files in `crates/mzlab-cli/src/`, `docs/agenti/cli-agenti.md`.

**Done means.** existing tests unchanged and green; catalog guards unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
