Read docs/coda/BRIEF.md.

# COMMANDS-FUZZY-CLI: CLI route for the fuzzy command search

**Goal.** Follow-up of COMMANDS-FUZZY (PR 4359): `mzlab-cli search commands TEXT --items FILE.json [--recent ID,...]` returning `cmd-fuzzy/1` from `mzlab_core::cmdfuzzy::route`, with schema, task words in `related.rs`, the MISSING case in `contract_tests.rs`, flag help and a byte parity test with site and app. Needs about 160 B of catalog room: trim without shortening summaries.

**Read first.** the merged PR of COMMANDS-FUZZY, `docs/agenti/cli-catalog.md`, `crates/mzlab-cli/src/contract_tests.rs`.

**Done means.** parity test green; catalog guards unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
