Read docs/coda/BRIEF.md.

# APP-START-FRAMES-REAL

**Goal.** Take frames at 50 ms steps from the real Linux window (`e2e_window.py` under xvfb) before and after the window-colour change of PR 4573, and check by hand on macOS and Windows. If a flash remains, build the window hidden and show it at the page's first paint with a 1.5 s fallback.

**Read first.** `e2e_window.py`, the start code of PR 4573.

**Done means.** Frames in the PR and the step in the Linux window job.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
