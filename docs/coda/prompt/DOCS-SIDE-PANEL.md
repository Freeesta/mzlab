Read docs/coda/BRIEF.md.

# DOCS-SIDE-PANEL

**Goal.** Open the documentation in a side panel inside the app instead of a new page. A drawer with the docs page in a same-origin iframe, a button "open in a full tab", Esc closes it (`ESC.registra`), Slate colours, focus moved in and back, an accessible name. The page CSP has no `frame-src`, so `default-src 'self'` applies. Desktop app: check whether `site/docs` is bundled; if not, bundle it (offline install) or open the online page in the system browser.

**Read first.** `mzlab/web/help.js`, `index.html` (`#docslink`), `barra.js`, `azioni-esc.js`, `app.css`, `crates/mzlab-desktop/tauri.conf.json`.

**Done means.** The link opens the drawer, Esc closes it, axe is clean, the app opens the same content, test in `tests_e2e/`.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Reference the issue and list this ID in the PR as described in the brief. Track concrete follow-ups in GitHub Issues.
