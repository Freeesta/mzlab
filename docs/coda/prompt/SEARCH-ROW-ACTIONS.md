Read docs/coda/BRIEF.md.

# SEARCH-ROW-ACTIONS: more than one action per result, and pinned searches

**Goal.** Each search row has one action (Enter). Raycast opens an action list on a row (⌘K / Tab), Linear saves views. Add:
- on a row, → or Tab opens its actions: copy m/z, copy formula, copy as text line (`C9H8O4 [M-H]- 179.0350`), XIC, add to the target list of the Extract ions panel, mark on the open spectrum, add a note to the feature, open PubChem; only the actions that fit the row's kind;
- ☆ on a query pins it: pinned queries appear first when the field is empty (above recent commands), up to 10, reorderable, removable; kept in the browser/app storage only (localStorage; owner choice 9 Dec 2026), never in session files (page works without it);
- `copy` on a group header copies the whole group as TSV.

**Where.** Interface only, on the one combobox of FIELD-COMPONENT (needs it merged). Rows already carry their data (and verbs, once SEARCH-ROUTE-CLI is merged): actions are a per-kind list in JS, no logic. Screen reader names and keys documented; no shortcut that the browser or the app menu already uses (check `docs/agenti/` shortcuts).

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/ricerca.js`, `docs/coda/prompt/FIELD-COMPONENT.md`, `.claude/rules/` frontend rules.

**Done means.** e2e: Tab on an ion row shows its actions, "Copy m/z" puts the value in the clipboard; a pinned query survives a reload and comes first; group copy gives TSV with a header line.

**Out of scope.** Saving pins inside session files: the owner chose browser/app storage only (9 Dec 2026).

**Follow-ups.** Closing step of the brief. Estimated cost: small-medium.
