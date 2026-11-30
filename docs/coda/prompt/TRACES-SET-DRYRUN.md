Read docs/coda/BRIEF.md.

# TRACES-SET-DRYRUN: A dry run for the traces file

**Goal.** `mzlab-cli table row T.mzfeat --id LIST|all --traces --index DIR --dry-run` prints, without reading any trace, the ids it would write, the `.mzidx` it needs (and which are missing) and the estimated size of the `.mztraces`.

**Why.** The CLI rule asks for a check or `--dry-run` where it makes sense; a set over a large table opens every index and can write tens of megabytes. PHONE-TRACES left it out because the compact `commands --json` was at 32,997 of 33,000 bytes and the flag did not fit.

**Read first.** `crates/mzlab-cli/src/table_row_cmd.rs`, `crates/mzlab-cli/src/catalog_tests.rs` (the compact catalog guard), `docs/agenti/cli-agenti.md`.

**Already on main (re-check before coding).** `table row --id LIST|all --traces` writes the set; `--dry-run` is not accepted by `table row`. Check the live headroom with `python3 tools/controlla.py` first: if the flag still does not fit, shorten other catalog text (never raise the guard).

**Done means.** 1. The flag, with stable `--json` keys and a schema, exit codes as the command. 2. A test that the dry run reads no `.mzidx` bytes and names a missing index. 3. Catalogs updated and the guard still under its limit.

**Out of scope.** The page and the app routes (the dry run is a CLI check).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
