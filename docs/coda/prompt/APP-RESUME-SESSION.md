Read docs/coda/BRIEF.md.

# APP-RESUME-SESSION: reopen the last session at start

**Goal.** As the owner chose (see the row's note): (a) nothing, the app always starts empty with the Recent list; (b) one button "Reopen last session (N files)" on the start page; or (c) the last files reopen by themselves. This prompt builds (b) or (c).

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Launching: "Restore the previous state when your app restarts so people can continue where they left off". Today the cold start (`QQRESET.cold()`, `reset.js`) wipes files, session and notebook on purpose at every launch; kept indexes (`kept.rs`) already make a reopen fast (0.012 s for 12 files against 3.4 s).

**Read first.** `crates/mzlab-desktop/shim/desktop-shim.js` (cold start), `mzlab/web/reset.js` (`KEEP_LS`), `store.rs` (`files.json`), `kept.rs`, APP-UPDATE-SAFE-RELAUNCH (reopens the same files after an update: reuse its path, do not build a second one), APP-RECENT-FILES, `docs/agenti/reset.md`.

**Scope.**
- At exit (and at every change of the file list) keep "last session": the registered paths in order, which are shown, the active view. Never results or edits (APP-QUIT-RESULTS covers unsaved work).
- (b): a button on the start page, above Recent; one click reopens; files not found are listed, the rest opens. (c): the same reopen runs by itself after the first paint, with a visible "Reopening N files... Cancel" line; started by a double click on a file, the app opens that file instead.
- A session that made the app crash at start is not retried by itself: after an unclean exit (c) falls back to the button.
- App only; the site already restores from OPFS.

**Done means.** Unit tests of the saved-session rules; `e2e_shim.py` steps: close with 3 files, start, reopen (button or automatic), one file missing, unclean exit. `python3 tools/pre_pr.py` green.

**Out of scope.** Restoring zoom, panels and peak edits; several sessions.

**Follow-ups.** Closing step of the brief.
