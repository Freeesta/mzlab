Read docs/coda/BRIEF.md.

# CLI-MESSAGES-POLISH: clearer CLI messages found by the audit

**Goal.** `file inventory` and `file verify` print `?` as the file name on a non-wiff input; the `file index` hint should name `--cache`. Fix the messages through their `err.*`/hint keys, keep exit codes and JSON keys. Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `docs/agenti/cli-agenti.md`, `docs/agenti/wiff-full-spec.md`, `docs/agenti/cli-index-cache.md`.

**Done means.** tests pin the new texts; exit codes unchanged. `python3 tools/pre_pr.py` green.

**Out of scope.** Renaming JSON keys (CLI-SCHEMA-KEYS).

**Follow-ups.** Closing step of the brief.
