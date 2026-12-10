Read docs/coda/BRIEF.md.

# SEARCH-SETTINGS-FIND: every setting can be found and changed from the search box

**Goal.** In VS Code and Figma the command palette reaches each preference. In mzLab the search finds "Settings" (one command) but not `tolerance`, `dark`, `decimals`, `noise`. Make each setting a search entry: typing `dark` shows "Theme: dark (now: system)" with the choices as rows; Enter applies; `ppm`/`tolerance` shows the m/z tolerance setting with its current value and opens Settings scrolled to it; a toggle (`gradient on chromatogram`) flips directly and says so. Panel display options (`smoothing`, `scan markers`) already exist as commands: keep them, do not duplicate.

**Where.** Interface only: one list of settings with i18n name + keywords (`lang/en/settings.js`), read from the existing settings code (no second registry; if settings are not described by data today, make the existing description data and use it in both places). Engine parameters that are `--set` in the CLI are already listed by the CLI (`--set` help): no new route; the PR states this as the reason there is no CLI part.

**Read first.** `mzlab/web/paletta.js`, `mzlab/web/barra.js`, `mzlab/web/lang/en/settings.js`, the settings dialog code (grep `cmd.settings`), `.claude/rules/` frontend rules, `docs/agenti/i18n*.md`.

**Done means.** e2e: `dark` + Enter sets the dark theme; `tolerance` opens Settings at the tolerance field; every setting has a keyword line (a test fails if a new setting has none); English keys only.

**Out of scope.** New settings.

**Follow-ups.** Closing step of the brief. Estimated cost: small.
