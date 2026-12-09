Read docs/coda/BRIEF.md.

# DRAW-FAIL-FAST: Draw says at once when Ketcher fails to start

**Goal.** A script error while Ketcher's module evaluates (for example an EvalError) shows «Ketcher did not start» only after the 60 s wait: `disegno-avvio.js` listens only to load errors of SCRIPT elements. Catch evaluation errors of the frame too and show the message at once. From the Ketcher report checked in PR 4356 (hints, not yet verified).

**Read first.** `mzlab/web/disegno-avvio.js`, `docs/agenti/drawing.md` (at its byte cap: remove before adding).

**Done means.** an e2e that injects a failing module sees the message within 2 s; nothing changes when Ketcher starts. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
