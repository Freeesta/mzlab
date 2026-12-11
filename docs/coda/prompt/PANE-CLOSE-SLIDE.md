Read docs/coda/BRIEF.md.

# PANE-CLOSE-SLIDE: closing the Data side panel without a jump

**Goal.** When the side panel of the Data view closes (header toggle or the active tool button), the panels take the full width in one frame while the pane is still fading over them: a slow-motion recording (CPU 6x, screencast) shows the cards jumping left, layout shift ~0.2 (sources `v-workspace`, `.card.pnl`). Files: `mzlab/web/barra.js` (close, applyLayout), `mzlab/web/transizioni.css`, `mzlab/web/pannelli.js` (refit). Measure with the recording scripts of PR "Opening without jumps" (layout-shift + frame diff). Choice: either the pane leaves first and the panels refit after its fade, or the width animates with one refit at the end (no canvas redraw per frame).

**Read first.** The files named in the goal and their area file under `docs/agenti/` (written by PR 4673).

**Done means.** Done when closing and opening the panel give layout shift ≤ 0.02 in a new step of `tests_e2e/e2e_cls.py` and the cards never overlap the fading pane. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
