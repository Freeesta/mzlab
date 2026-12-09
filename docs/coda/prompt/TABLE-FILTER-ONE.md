Read docs/coda/BRIEF.md.

# TABLE-FILTER-ONE: one filter rule for tables and lists

**Needs first.** TEXT-READ-CORE and FIELD-COMPONENT merged.

**Goal.** Each list filters its own way with a plain "contains": reference lists (`liste.js` `#lst-q`), targets (`liste-target.js` `#ts-filter-txt`), instrument log (`registro-serie.js`), MSn experiments (`msn-elenco.js`), neutral losses (`tables.js` `#nl-q`), map table (`mappa-tabella.js`). Give them one rule: words in any order (all must match, accents ignored), plus numeric terms read by `read/1`: `mz > 300`, `mz 300-310`, `rt 4-5`, `305.12 5 ppm`. Matching is a pure Rust function over the rows the page sends (columns named by the caller), same in site and app.

**Read first.** the files above, `docs/agenti/mzfeat-table-view.md` (the feature-table filter bar: align with it, do not break it).

**Done means.** All listed filters on the one rule, an i18n hint text per field, e2e updated and listed in the PR.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
