Read docs/coda/BRIEF.md.

# PARAMS-EMPTY-FILE: an empty `--params` file is a usage error

**Goal.** `features` accepts an empty `--params` file as "no params" and exits 0, while a half-written one is a usage error (exit 2). An empty file is almost always a mistake (a failed redirect): make it a usage error with the same exit code and a message that names the file.

**Read first.** Seen in PR 4564; the params reader of `crates/mzlab-cli`, `docs/agenti/cli-agenti.md` (exit codes).

**Done means.** A test for an empty and a whitespace-only file on every command that reads `--params`; messages through the existing error keys. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
