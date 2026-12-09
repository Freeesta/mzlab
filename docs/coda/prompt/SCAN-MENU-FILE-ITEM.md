Read docs/coda/BRIEF.md.

# SCAN-MENU-FILE-ITEM: drop «File and instrument» from the Scan menu

**Goal.** PR 4349 put the file and instrument section in the Method window; the same item stays in the Scan menu. Remove it there (about 22 e2e, the Flow Explore tabs, the tour and the palette refer to it), keep the Method window as the one place.

**Read first.** the merged PR 4349, the menu area file named by `docs/agenti/INDICE.md` (grep `Scan menu`).

**Done means.** item gone, every test updated and listed in the PR; the palette command opens the Method window section. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
