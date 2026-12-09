Read docs/coda/BRIEF.md.

# SITE-RESTORE-VALIDATE: restored page state is validated before use

**Goal.** Values restored from saved JSON reach HTML unchecked: the file colour (`explore.js`, restored `sf.color` then used in `style="background:..."`), concentrations (`shell.js`, `samples.js` import). Stored keys used as dictionary lookups break on `constructor`: `ordine.js` (`TIME_UNITS[u]`), `settings.js` (`PALS[o.pal]`), `mappa.js`. Validate colours (`#rrggbb`), numbers, and use `Object.hasOwn` for lookups. From the site bug hunt of 7 December 2026 (re-checked on main on 9 December: still present).

**Read first.** `mzlab/web/explore.js`, `mzlab/web/shell.js`, `mzlab/web/samples.js`, `mzlab/web/ordine.js`, `mzlab/web/settings.js`, `tests_e2e/e2e_xss.py` (pattern).

**Done means.** an e2e restores a session with a hostile colour and `constructor` values: the page starts, nothing breaks out of the attribute. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
