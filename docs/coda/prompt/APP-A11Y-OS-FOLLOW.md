Read docs/coda/BRIEF.md.

# APP-A11Y-OS-FOLLOW: the app follows the system's accessibility settings

**Goal.** In the desktop app the system's own choices apply without a visit to the settings: Increase contrast / high-contrast themes, Reduce motion, larger text (Windows text scaling to 200 %), keyboard-only use of the window buttons, and a screen reader that names the window parts.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Settings: "Respect people's systemwide settings and avoid including redundant versions of them". Microsoft: test at 200 % text scaling, keyboard for every interaction, Narrator on critical flows. `docs/agenti/accessibility.md` covers the page with axe in a browser; the app-only parts (window buttons of `shim/desktop-shim.js`, the header as title bar, the traffic-light room) and the webviews' answers to the system settings were never checked.

**Read first.** `docs/agenti/accessibility.md`, `mzlab/web/settings.js` (`QA11Y`, the contrast setting), `app.css` (`prefers-contrast`, `forced-colors`, `prefers-reduced-motion` rules), `crates/mzlab-desktop/shim/desktop-shim.js` and `desktop-titlebar.css`, `tests/e2e_shim.py`.

**Scope.**
- A table first: for macOS (WKWebView), Windows (WebView2) and Linux (WebKitGTK), which media features each webview reports from which system setting (`prefers-contrast`, `forced-colors`, `prefers-reduced-motion`, text scale), from the engines' documentation, marked untried where no machine was used.
- With no app setting chosen, the app follows the system for contrast and motion; the app's contrast setting stays as an override and says "System" when untouched.
- Window buttons: reachable by Tab in a sensible place of the order, visible focus ring, names from `lang/` keys (today they are bare English literals in `desktop-shim.js`), correct in `forced-colors`.
- At 200 % text the header does not lose the window buttons or the tabs (same checks as APP-MIN-SIZE-SNAP at half the width).

**Done means.** `e2e_shim.py` steps with emulated `forced-colors`, `prefers-contrast: more` and `reduced-motion`; axe on the app page including the window buttons; i18n check passes. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A full screen-reader audit of the charts (the accessibility area file tracks it); the site's settings.

**Follow-ups.** Closing step of the brief.
