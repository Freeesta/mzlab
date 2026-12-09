Read docs/coda/BRIEF.md.

# APP-THEME-DEFAULT-AUTO: a new install follows the system's light or dark mode

**Goal.** If the owner said yes (row note): with no theme chosen, the app (and the site) starts in Auto, so a computer in dark mode gets the dark theme. A user who chose Light or Dark keeps the choice.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Settings: "an app can detect whether people are currently using Dark Mode"; defaults should suit most people without a visit to the settings. Today the `<!--tema-->` block of `mzlab/web/index.html` falls back to `light` and `uipRestore` in `settings.js` resets to `light`. The owner tuned the light look (Daylight tone, soft file palette); the dark palette was marked "to refine" in the colour study, which is why this is the owner's choice.

**Read first.** `index.html` (`<!--tema-->`), `settings.js` (`UIP.theme`, `uipApply`, `uipRestore`), `app.css` (`prefers-color-scheme` rules, tones only in light), `docs/agenti/` area file of the colours (grep `theme` in `docs/agenti/INDICE.md`), the dark screenshots of the e2e suite.

**Scope.**
- Before changing the default: screenshots of the main screens in dark (Data with 3 files, map, spectrum, Drawing, settings, report preview); list every dark defect (contrast under 4.5:1 for text, 3:1 for lines, file colours too close) and fix them or state them. Exported figures and the report stay on a white background in every theme: assert it.
- Then the fallback becomes Auto in both places; a stored choice is never rewritten; tests pin both.
- The settings keep the three-way choice.

**Done means.** e2e with `color_scheme="dark"` and no stored prefs shows the dark theme; with stored `light` shows light; axe contrast checks pass in dark on the screens above. `python3 tools/pre_pr.py` green.

**Out of scope.** New tones for dark; removing the theme setting.

**Follow-ups.** Closing step of the brief.
