Read docs/coda/BRIEF.md.

# ROW-TAGS: user tags on feature table rows, filter by tag

**Goal.** The user (or an agent) puts free tags on rows ("check", "IS", "TP?"), sees them in the table, filters by them and exports them.

**Why.** mzLab has per-row decisions on the feature card (`feature-decisions/1`) but no free labels. mzmine 4.11 added row tags.

**Read first.** `docs/agenti/mzfeat-table.md`, `docs/agenti/mzfeat-table-view.md`, `crates/mzlab-feat/src/view.rs`, `crates/mzlab-feat/src/filters.rs`, `docs/agenti/actor.md`, `docs/agenti/history-removed.md`.

**Scope.**
- Tags live in the view spec of the `.mzflow` (like `normalize` and `filter`), never in the `.mzfeat`: detection bytes unchanged. Each tag edit goes to the operation log with its `actor` and can be undone.
- Filter rule `tag` (has, has not); export column `tags` only when the table has tags.
- CLI: `table tag T.mzfeat --id N --add|--remove WORD` and `--list` (`--json`, `--dry-run`); site and app: right-click menu on a row and a chip in the filter bar. Parity test.

**Done means.** A table without tags exports the old bytes; undo works; `commands --find "tag rows" --json` finds it; catalog guards untouched. `python3 tools/pre_pr.py` green.

**Out of scope.** Colours per tag; tags on files.

**Follow-ups.** Closing step of the brief.
