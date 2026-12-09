Read docs/coda/BRIEF.md.

# FIELD-COMPONENT: one text field with suggestions for the whole page

**Needs first.** The search-box thread's PRs merged (search box cleanup #4342 and the follow-ups that jump to m/z/RT, add XIC of adducts, search features). Coordinate if they are still open.

**Goal.** Four combobox implementations exist: the search box list (`paletta.js`), the question dialog (`ask-suggerisci.js`), the molecule field (`molecules-field.js`) and Quick draw on top of it (`disegno-cerca.js`). Make ONE small module (ARIA combobox + listbox, no `<datalist>`) and move these four onto it, with the same behaviour everywhere:
- ↑ ↓ move, Enter uses the marked row, Esc closes the list only (a second Esc clears the field), Tab accepts the suggestion;
- a small chip next to the field says what the text was read as (kind from the engine: "formula", "m/z", "name"...), from i18n keys;
- errors: one calm note under the field, the style of `campi.js`, with the bad span marked; never blocks;
- history: last 10 entries per field kind in localStorage (optional: the page works without it), shown when the field is empty;
- the caller gives the rows; no logic in the component (all reading stays in Rust).

**Read first.** `mzlab/web/ask-suggerisci.js`, `molecules-field.js`, `paletta.js`, `disegno-cerca.js`, `campi.js`, `docs/agenti/number-fields.md`, `.claude/rules/` frontend rules.

**Done means.** Four callers on the one module, the old code removed, e2e updated and listed in the PR (keyboard and screen reader names), English i18n keys only.

**Out of scope.** Changing what the fields accept (FIELDS-USE-READER).

**Follow-ups.** Closing step of the brief.
