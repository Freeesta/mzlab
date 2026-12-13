Read docs/coda/BRIEF.md.

**Goal.** A partial read exits 3 only in `file convert` (and Flow runs). `file info`, `trace xic`, `spectrum get` and the other read commands on a cut file print the `warn.file.truncated` line on stderr but exit 0, and `file info --json` has no stable key for it. An AI agent reading only stdout and the exit code cannot tell. Make every reading command say it the same way.

**Read first.** `crates/mzlab-core/src/readers/outcome.rs` (`Losses`), `crates/mzlab-cli/src/` command dispatch and `docs/agenti/cli-agenti.md` (exit codes); `file info` schema `file_info/1`.

**Do.** One helper that, after a command read a sample with `Losses::partial()`, sets exit 3 (unless a worse code applies) and adds `partial: {declared, read, cause}` to the sample of `file info --json` (new optional key, schema version kept if additive per the catalog rules). Update the agent catalogs and their size guards (never raise 34,000 / 20,500 B). Tests with a cut synthetic mzML and a cut Waters folder.

**Done means.** `file info`, `trace xic`, `spectrum get` on a cut file exit 3. Only `file info --json` requires the new `partial` key. Catalogs updated, `python3 tools/pre_pr.py` green.

**Out of scope.** Changing reader recovery rules.

**Follow-ups.** Closing step of the brief.
