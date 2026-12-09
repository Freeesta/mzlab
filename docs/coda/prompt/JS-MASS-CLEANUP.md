Read docs/coda/BRIEF.md.

# JS-MASS-CLEANUP: no mass arithmetic in the page

**Needs first.** TEXT-READ-CORE merged.

**Goal.** The rule is "all logic in Rust". Two small leftovers compute chemistry in JS: `massOf` in `mzlab/web/tables.js` (monoisotopic mass of a formula from the elements table) and the formula multiplication in `mzlab/web/liste-nomi.js`. Replace them with engine calls (`api/formula` or `read/1`), keep the displayed numbers identical (check the e2e and add a unit test if missing).

**Read first.** `mzlab/web/tables.js`, `mzlab/web/liste-nomi.js`, `docs/agenti/xic-discard.md`.

**Done means.** No formula parsing or mass sum left in those files (grep for `[A-Z][a-z]?` regexes used to compute, not to format); listed in the PR.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
