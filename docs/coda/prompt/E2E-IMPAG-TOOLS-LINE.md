Read docs/coda/BRIEF.md.

# E2E-IMPAG-TOOLS-LINE: the layout sweep never checks the `#tools` bar once a panel is open

**Goal.** `tests_e2e/e2e_impaginazione.py` checks the controls of the `#tools` bar (file selector, «+ Chromatogram», «Method», ...) in every state with a panel open, and reports a focused control as «under the header» only when the header or the panel bar really covers it.

**Why.** Found while fixing E2E-IMPAGINAZIONE-FLAKE. `CHECK` takes `hb = max(header bottom, #pbar bottom)` as the line under which a control that scrolls with the page is in sight, for every control outside the header and `#pbar`. `#tools` sits ABOVE `#pbar` in the page, so with the page not scrolled all its buttons are counted as scrolled away and skipped: measured at 768x1024 touch (header bottom 49, `#pbar` 99-145, 7 of 7 `#tools` buttons skipped) and at 1280x800 (header 42, `#pbar` 80-120, 7 of 7 skipped). No overlap, cut, covered or small-target check runs on them after «Load data»; they are checked only on the empty page and with the files picked, when `#pbar` is hidden. The same line makes the focus check report a `#tools` button that is in full sight (`#np-method`, bottom 97, between the header and `#pbar`) as «under the header».

**Read first.** `tests_e2e/e2e_impaginazione.py` (`CHECK`: `hb`, `clipOf`, the focus check), `docs/agenti/accessibility.md`, `mzlab/web/app.css` (`#pbar{position:sticky}`), `mzlab/web/pbar.js`.

**Done means.** 1. The line of sight of a control is the bottom of what really covers it: the header, and `#pbar` only when `#pbar` is stuck over the control's place (compare the rectangles, not the order in the page). 2. A step proves it: a `#tools` button under a panel is in the list of checked controls, and a focused control scrolled under the stuck `#pbar` is still reported. 3. Every finding the wider check brings up in `#tools` is fixed in the page (never excluded), each named in the PR body with its rectangle. 4. `python3 tools/verifica.py --only e2e_impaginazione` green, run time inside the 420 s cap.

**Out of scope.** The waits of the sweep (fixed by E2E-IMPAGINAZIONE-FLAKE); other layout tests.

**Follow-ups.** Closing step of the brief.
