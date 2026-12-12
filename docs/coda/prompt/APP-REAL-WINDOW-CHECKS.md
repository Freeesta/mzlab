Read docs/coda/BRIEF.md.

# APP-REAL-WINDOW-CHECKS: the app's hand checks in real windows, one pass

**Goal.** One chat, one PR, 9 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/APP-REAL-WINDOW-CHECKS.md`; read it first.

1. **APP-QUIT-REAL-WINDOW**: A test in the real window (tauri-driver, `crates/mzlab-desktop/tests/e2e_window.py`) that draws a molecule, asks the app to quit and sees the «Your drawing is not saved» dialog, then Cancel keeps the app open and «without saving» closes it.
2. **APP-KEYS-REAL-WINDOW**: Check by hand, in real Windows and Linux app windows, that the app keys of PR 4590 work and do not clash with the system.
3. **APP-QUIT-JOBS-REAL**: Try the quit question in the real Linux window (`e2e_window.py`) and by hand with Cmd+Q on macOS; reset the "job answered" flag when the Draw question is cancelled.
4. **APP-WEBVIEW-REAL-WINDOW**: In the real Linux window (`e2e_window.py`) assert the context menu is suppressed and F5 leaves the page state; check by hand on Windows and macOS (screenshots) that the report's Print works in each webview, else the button offers Save as PDF/HTML and …
5. **APP-NARROW-REAL-WINDOW**: Check the 500 px minimum width and Windows Snap Layouts in the real Windows 11 and macOS windows: run the app, snap or tile the window to half of a 1366 x 768 screen, take screenshots of Data and Drawing, fix what overflows.
6. **APP-START-FRAMES-REAL**: Take frames at 50 ms steps from the real Linux window (`e2e_window.py` under xvfb) before and after the window-colour change of PR 4573, and check by hand on macOS and Windows.
7. **APP-LINKS-MAC-WIN-CHECK**: Proof that in the macOS and Windows app a `target="_blank"` link, a `window.open` and a plain outside link reach the system opener and the window stays on the app, as on Linux.
8. **APP-WINDOW-STATE-MAC-WIN**: Run the five hand checks of PR 4476 (Limits section) in the real macOS and Windows windows and fix what differs.
9. **APP-LINUX-FRAME-CHECK**: On Linux the app window can be resized from every edge, has a shadow, tiles with the desktop's keys (Super+Left / Right) and maximises, under GNOME and KDE, Wayland and X11.

**Read first.** `docs/coda/parti/APP-REAL-WINDOW-CHECKS.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: APP-REAL-WINDOW-CHECKS`.
