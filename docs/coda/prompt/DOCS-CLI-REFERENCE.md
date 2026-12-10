Read docs/coda/BRIEF.md.

# DOCS-CLI-REFERENCE: One generated reference page per mzlab-cli command family

**Goal.** The documentation lists every command of `mzlab-cli` with its usage, flags, output schema and exit codes, generated from the command table, never typed by hand, so it cannot drift from the binary.

**Read first.** `docs/agenti/manual.md`; `docs/agenti/cli-catalog.md`; `tools/cli_doc.py` (how agent docs blocks are generated from `help-md`); `docs/manual/cli/index.md`.

**Choices.** A generator (extend `tools/cli_doc.py` or a new `tools/manual_cli.py`) writes `docs/manual/cli/ref-<family>.md` from `mzlab-cli commands --json` (or `help-md`), adds them to `SUMMARY.md` under a "Command reference" section, and has `--check` like `cli_doc.py`. The commands of the hidden Flow interface (`flow *`, `llm *` plans) are left out while Flow is hidden; the build's `WORDS` check must still pass.

**Done means.** (1) Every command family has its page, generated. (2) A test fails when a page differs from the generator output. (3) `python3 tools/build_manual.py --check` passes. (4) `cli/index.md` links the reference.

**Follow-ups.** Closing step of the brief.

**Out of scope.** Flow (mzFlow) pages while it is hidden; anything not named in the goal.
