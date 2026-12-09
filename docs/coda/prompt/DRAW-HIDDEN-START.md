Read docs/coda/BRIEF.md.

# DRAW-HIDDEN-START: Ketcher starts when Draw is opened from another page

**Goal.** `start()` keeps `loading="lazy"` on `#kframe` when Ketcher is started from another page (`TPDraw.load` from the infusion graph, FAIR, checks) while `#v-draw` is hidden. Check in Chromium and WebKit whether the frame waits; if so drop the attribute in `start()`. From the Ketcher report checked in PR 4356 (hints, not yet verified).

**Read first.** `mzlab/web/disegno-avvio.js`, `docs/agenti/drawing.md`.

**Done means.** e2e from the infusion graph loads a structure without opening Draw first, in Chromium and WebKit; or the row closed with the evidence that it does not wait. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
