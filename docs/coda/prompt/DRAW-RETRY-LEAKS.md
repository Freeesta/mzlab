Read docs/coda/BRIEF.md.

# DRAW-RETRY-LEAKS: «Try again» in Draw leaves no doubles

**Goal.** After «Try again», check for a second `#tp-paste-chip`, doubled `keydown` listeners (`disegno-appunti.js`, `disegno-radicale.js`) and evidence colours no longer cleared by an edit (`listening` flag of `disegno-evidenza.js`); fix what is real. From the Ketcher report checked in PR 4356 (hints, not yet verified).

**Read first.** `mzlab/web/disegno-avvio.js`, `mzlab/web/disegno-appunti.js`, `mzlab/web/disegno-radicale.js`, `mzlab/web/disegno-evidenza.js`.

**Done means.** an e2e runs «Try again» twice and asserts one chip, one paste per shortcut and colours cleared on edit. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
