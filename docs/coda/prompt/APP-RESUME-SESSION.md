Read docs/coda/BRIEF.md.

# APP-RESUME-SESSION: a button that reopens the last session

**Goal.** The start page of the app shows one button "Reopen last session (N files)" above the Recent list. One click reopens the files of the last run. The app still starts empty: nothing reopens by itself.

**Why.** Owner's choice (9 Dec 2026) among start empty / a button / reopen by itself, after the desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Launching: "Restore the previous state when your app restarts so people can continue where they left off". Today the cold start (`QQRESET.cold()`, `reset.js`) wipes files, session and notebook at every launch; kept indexes (`kept.rs`) already make a reopen fast.

**Read first.** `crates/mzlab-desktop/shim/desktop-shim.js` (cold start), `mzlab/web/reset.js` (`KEEP_LS`), `store.rs` (`files.json`), `kept.rs`, APP-UPDATE-SAFE-RELAUNCH (reopens the same files after an update: reuse its path, do not build a second one), APP-RECENT-FILES (same start-page block and commands style), `docs/agenti/reset.md`.

**Scope.**
- At every change of the file list and at exit keep "last session" in the app data folder: the registered paths in order, which are shown, the active view. Never results or edits (APP-QUIT-RESULTS covers unsaved work). The cold start does not delete it.
- The button appears only when a last session with at least one file exists; its label carries the count. One click registers the files through the same path as the system dialog; files not found are listed by name in one notice, the rest opens.
- Once the user opens anything else in the new run, the button goes away (the new run becomes the last session at its first change).
- `lang/` keys; keyboard reachable; app only (the site already restores from OPFS: limit stated in the PR).

**Done means.** Unit tests of the saved-session rules (order, shown, missing, replaced by a new run); `e2e_shim.py` steps: close with 3 files, start empty with the button, click, files back; one file missing. `python3 tools/pre_pr.py` green.

**Out of scope.** Reopening by itself; restoring zoom, panels and peak edits; several sessions.

**Follow-ups.** Closing step of the brief.
