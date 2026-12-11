Read docs/coda/BRIEF.md.

# TEXT-READ-CLI: the CLI route of the text reader (`mzlab-cli ion read`)

**Goal.** `read/1` (`mzlab_core::textread`, `docs/agenti/text-read.md`) has its site and app routes but no CLI route, because `commands --json` is 31,976 B against its 32,000 B guard. Make room without raising the guard and without shortening any command summary, then add the command.

**Old attempt.** The patch `text-read/old-attempt-text-read-core.patch` of the project files (branch `claude/text-read-core`) has the `unit` compaction in `catalog/doc.rs`, `catalog/find_read_tests.rs`, rows for `for-agents.md` and a fixture `tests/dati/text_read.json` (71 cases): take what the reader here lacks, never its second reader.

**Room.** Find at least 160 B in the compact listing (`crates/mzlab-cli/src/catalog/doc.rs`, `catalog.rs`): members the reader can derive (for example the `unit` of a flag that its help already ends with after the last comma; the abandoned branch `claude/text-read-core` has that change in `doc.rs` and `catalog_restore_tests.rs`, read it and redo it on `main`), and shared help texts that repeat. `catalog_tests.rs` must still restore every flag and argument from the listing.

**Command.** `mzlab-cli ion read TEXT [--set hr=1 pol=+ want=K,.. ans=N] [--out PATH]`: prints the `read/1` of `mzlab_core::textread::route_counted`, byte for byte what the page and the app answer; exit 0 a reading, 2 nothing valid or wrong usage (the answer is still printed), 6 file not written. A ready version (command file, tests, help snapshot, catalogue and contract entries) is the patch `text-read/ion-read-cli.patch` in the project files; apply it to `main`, regenerate `tests/data/help/help_snapshot.txt` with `MZLAB_UPDATE_HELP=1` and the command list of `docs/agenti/cli.md` with `python3 tools/cli_doc.py`, never by hand. `--json` is accepted (the data is JSON already).

**Discoverability.** `related_rows.rs` task words (typed text, reading, number, m/z, rt, range, expression, formula, adduct, smiles, inchi) and one `find_tests.rs` case: `commands --find typed text` finds `ion read`. Add the route to the task table of `docs/agenti/for-agents.md` if it has room.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** `ion read` listed in `commands --json` under the 32,000 B guard, a byte parity test of the CLI against the route (`parity_read.rs` bodies), `docs/agenti/text-read.md` no longer says "No CLI route yet".

**Out of scope.** Any change of the reader itself.

**Follow-ups.** Closing step of the brief.
