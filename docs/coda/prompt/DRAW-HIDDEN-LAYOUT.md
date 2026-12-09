Read docs/coda/BRIEF.md.

# DRAW-HIDDEN-LAYOUT: start Ketcher from a hidden Draw page with a real size

**Goal.** Ketcher must start from another page (infusion graph, FAIR, checks) while `#v-draw` is hidden, and still show its bars and zoom correctly when Draw is opened. Lay the page out off screen instead of `display:none`, or refit and resize after it is shown. Then bring back the `loading` fix and its test that PR 4446 reverted.

**Read first.** `mzlab/web/disegno-avvio.js`, `docs/agenti/drawing.md`, the reverted change of PR 4402 and PR 4446.

**Done means.** e2e in Chromium and WebKit: a structure loads from another page without opening Draw first, and after opening Draw the toolbars and the zoom are all present and sized. `python3 tools/pre_pr.py` green. Row DRAW-HIDDEN-START stays until this one is done.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
