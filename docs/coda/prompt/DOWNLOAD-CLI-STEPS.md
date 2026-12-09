Read docs/coda/BRIEF.md.

# DOWNLOAD-CLI-STEPS: download page explains the CLI install

**Goal.** `README.md` and `DOWNLOAD.md` do not mention `tools/install.sh`, the macOS `xattr` step, Windows `curl.exe` + `Get-FileHash`, or `mzlab cli` in the app. Add them to `DOWNLOAD.md` (docs only; `docs/agenti/cli.md` and `cli-agenti.md` are at their 25,600 B ceiling: link, do not copy). Found by the external CLI audit of December 2026 (PR 4371).

**Read first.** `DOWNLOAD.md`, `README.md`, `tools/install.sh`, `docs/agenti/cli-agenti.md`.

**Done means.** the steps tried in a clean container where possible (Linux), commands copied from the scripts; `tools/check_link_docs.py` green. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
