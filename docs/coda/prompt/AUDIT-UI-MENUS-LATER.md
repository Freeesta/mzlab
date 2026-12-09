Read docs/coda/BRIEF.md.

# AUDIT-UI-MENUS-LATER: Parked packages of the bars-and-menus study

**Goal.** This row parks the packages of `docs/studies/UI_MENUS_STUDY.md` (section 9) that were not queued, so the queue stays short. It is not launched as one task: items go in order of how often their menu is used (owner, 9 Dec 2026: the coordinator picks, most-used menus first); the chat does that item only, in one PR, and edits this file to remove it. When the list is empty the row and this file are deleted.

**Read first.** The study (the section named by each item); `docs/agenti/data-bar.md`, `docs/agenti/actions.md`; the merged state of `UI-MORE-REMOVE`, `UI-XIC-ONE-ENTRY`, `UI-HIDE-IDLE`, `UI-NAMES`.

**The parked items.**
5. "Files (n)" replaces "Hide panels" + "Files": one button shows and hides the side panel on its Files page, as the narrow layout does (4 A.3). Files: `barra.js`, `area-lavoro.js`, tour.
6. Under 900 px the add buttons become one "+ Add" menu, so the work-area bar fits 390 px without sideways scroll; the bar becomes a `role="toolbar"` with a name and arrow keys (F11, F14).
7. The chip of the panel bar drops the file name when one file is loaded (section 7). Coordinate with `TIP-SINGLE-FILE-LEGEND`.
8. About button: an "i" icon instead of the speech bubble; owner decides whether "Report a bug" and "Suggest an improvement" stay in the gear panel or move to About (F12).
9. A visible home in the panel bar or a header popover for the panel functions found only in the right-click menu (Peak labels, Freeze spectrum, Isotope pattern of formula...); the four tools of the map header (mark, snap, sight, 3D) move to the panel bar (F13).
10. Short `aria-label` on the icon-only buttons of the panel bar; the long sentence stays as tooltip (F14).
11. One noun for the background family across the panel bar, the correction menu and the right-click menu, after PR #3878 (F9).
12. Alternative B, three rows: the work-area bar disappears (4 B). Owner decision after the first four packages have been used for a while.

**Done means.** For the chosen item: the behaviour of its study section, an e2e for it, no test skipped, docs of the area updated, before/after screenshots at 1440 and 390 px (or the waiver the brief allows), `python3 tools/pre_pr.py` green; this file no longer lists the item.

**Out of scope.** Doing more than one item per PR; engine, CLI or saved-format changes (every item is interface only; say so in the PR body).

**Follow-ups.** When the last item is done, the closing step of the brief: the PR body's `## Queue` section lists this row to remove.
