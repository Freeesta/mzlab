Read docs/coda/BRIEF.md.

# ITALIAN-SEARCH-KEYWORDS

**Goal.** The repo is English only. Four search keyword keys of `mzlab/web/lang/en/commands.js` still carry Italian words: `cmd.iso.kw`, `cmd.disp.kw`, `cmd.gradient.kw` and `cmd.pressure.kw`. Replace them with English keywords only; keep the English words already there and add English synonyms a user may type (isotopic pattern, mobile phase, pump pressure).

**Read first.** `mzlab/web/lang/en/commands.js`, `tests/test_i18n*.py`.

**Done means.** No Italian word of those four keys is left under `mzlab/web/`; `python3 tools/controlla_i18n.py` and the palette e2e tests pass; the PR body lists the keywords before and after.

**Out of scope.** Other keys.

**Follow-ups.** None known; note any in the PR's Queue section.
