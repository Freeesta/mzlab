Read docs/coda/BRIEF.md.

# APP-UPDATE-STATUS-CHIP: a lasting "New version available" chip

**Goal.** While a newer version is downloaded and not installed, a small chip "New version available" (download icon) sits at the bottom right of the app window; a click reopens the "Ready to install" box. It goes away once the version is installed.

**Why.** Owner decision (8 Dec 2026, TeamViewer-like update). Today the corner box, once closed, hides that version for good (`qqq.rel.seen`) and only a manual check brings it back.

**Read first.** `mzlab/web/aggiorna-app.js`, `aggiorna.js` (`corner`, `seenOf`), the box added by APP-UPDATE-BACKGROUND, `docs/agenti/` UI rules (grep `INDICE.md` for buttons, chips, colours, icons). Owner UI choices: 6 px corner radius on buttons, pill shape for chips, neutral interface colours.

**Scope.**
- Chip in the existing bottom area of the window (find it; do not add a new bar if one exists), keyboard reachable, `aria-label`, `lang/` keys.
- Closing the box no longer hides the version: it only collapses to the chip. `qqq.rel.seen` keeps its meaning for the plain notice of builds that cannot self-update.
- Phone and narrow layouts: chip collapses to the icon.
- If the site has a waiting service-worker update state, offer the same chip with "Reload to update" (check first; if it does not exist, say so in the PR body and stop there).

**Done means.** e2e: close the box, chip stays, click reopens; axe clean; screenshot only if asked. `python3 tools/pre_pr.py` green.

**Out of scope.** Download logic (APP-UPDATE-BACKGROUND).

**Follow-ups.** Closing step of the brief.
