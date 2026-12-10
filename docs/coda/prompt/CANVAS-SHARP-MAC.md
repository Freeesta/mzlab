Read docs/coda/BRIEF.md.

# CANVAS-SHARP-MAC: soft chart text in the Mac app

**Goal.** Owner's report: chart text looks soft at normal zoom in the Mac app and sharp when zoomed. On the real Mac app (WKWebView, Retina) screenshot a chromatogram and a spectrum at 2x and compare with the same page in Chrome.

**Measure.** Per canvas print `width/clientWidth`, `getBoundingClientRect().width`, `devicePixelRatio`, `visualViewport.scale`, and any CSS `zoom`/`transform` on ancestors (`header,#dfiles,#tools` use `zoom:var(--z)`; `transizioni.js` animates `scale`). `shell.js setup()` already sizes canvases at clientWidth x dpr, so the cause is likely app-specific.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The cause is named with numbers and fixed, with an e2e on the real app.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
