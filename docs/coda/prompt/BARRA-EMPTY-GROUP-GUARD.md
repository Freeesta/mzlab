Read docs/coda/BRIEF.md.

# BARRA-EMPTY-GROUP-GUARD: a bar group caret with no entry opens an empty menu and throws

**Goal.** Clicking a group caret of the bar (`#stbar [data-cmd-car]`) whose entries are all unavailable for the loaded data opens nothing and throws nothing, with a test that proves it.

**Why.** Found by `e2e_menu_viewport` (PR #3911). Since UI-MORE-REMOVE the only carets left are the `scan` and `form` groups, hidden and empty in every state tried (full scan, MS2, MRM). A programmatic click on one calls `openMenu(anchor, [])` in `mzlab/web/barra.js`: it appends an empty `#stmenu`, then `(m.querySelector("[aria-checked=true]") || btns[0]).focus()` throws `Cannot read properties of undefined (reading 'focus')`. A real user cannot click a hidden caret, so the value is low; keyboard paths (`onBarKey`, `data-cmd-main` forwards to the caret click) were not checked.

**Tried and closed.** PR #3918 (closed unmerged): in `openGroupMenu`, `const rows = groupRows(c); if (rows.length) openMenu(anchor, rows);`, plus an `e2e_barra` step "group carets: no empty menu, no page error" (clicks every `#stbar [data-cmd-car]`; an open `#stmenu` must have buttons; no window `error`). The step failed without the guard and passed with it. It was not merged because `e2e_impaginazione` (its OPENERS list clicks every `[aria-haspopup]`; `barra.js` is in its `covers`) failed in 3 of 4 CI runs carrying the guard, always the same finding: `768x1024 touch light MRM › np-method: under the header button#np-method.imp«Method» has the focus` (iPad portrait, MRM pass). It passed locally with the guard, also pinned to one core. There was no CI baseline without the guard; see the row E2E-IMPAGINAZIONE-FLAKE, which shows the same step failing on main nightlies.

**Read first.** `mzlab/web/barra.js` (`openMenu`, `openGroupMenu`, `groupRows`, `closeMenu`), `tests_e2e/e2e_barra.py`, `tests_e2e/e2e_impaginazione.py` (`OPENERS`, `look()`), `docs/agenti/data-bar.md`.

**Done means.** 1. E2E-IMPAGINAZIONE-FLAKE is merged, so the iPad MRM pass is stable on main. 2. The guard (or a better one: hide the caret when its group is empty) and the `e2e_barra` step, which fails without the fix. 3. Keyboard path checked: Enter/ArrowDown on a group's main button with an empty group does not throw. 4. `e2e_impaginazione` green at least 10 times in a row with the change, or the PR body names why the guard changes what its OPENERS loop sees and fixes that.

**Out of scope.** The bar's layout, the removed More menu, other popovers.

**Follow-ups.** Closing step of the brief.
