Read docs/coda/BRIEF.md.

# ION-RATIO-SITE: show the EU ion-ratio check in the interface

**Goal.** The owner asked (8 December) to follow the EU guidelines and to show the check in the site too. PR 4321 added `ratio_ok_eu` beside `ratio_ok` in the engine routes, but no page shows the MRM ion-ratio table. Show both checks, soberly, where MRM results of a sample are read (pick the place, declare it in the PR), with the tolerance used.

**Read first.** the merged PR 4321, the MRM area files named by `docs/agenti/INDICE.md` (grep `ratio`).

**Done means.** an e2e on a synthetic MRM file with one ratio inside 30 % but outside the EU tolerance; texts through `lang/` keys; app the same page. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
