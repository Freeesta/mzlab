# APP-REAL-WINDOW-CHECKS: parts

The full prompts of the rows merged into `APP-REAL-WINDOW-CHECKS` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/APP-REAL-WINDOW-CHECKS.md`.

## APP-QUIT-REAL-WINDOW: try the close question in a real app window

**Goal.** A test in the real window (tauri-driver, `crates/mzlab-desktop/tests/e2e_window.py`) that draws a molecule, asks the app to quit and sees the «Your drawing is not saved» dialog, then Cancel keeps the app open and «without saving» closes it.

**Why.** The Draw quit guard (`quit_guard.rs`) was checked only by a Rust rule test, a node test with a fake Tauri and a compile check; no real window was driven. Cmd+Q on macOS could not be tried at all.

**Read first.** `docs/agenti/drawing-unsaved.md`, `quit_guard.rs`, `e2e_window.py`, memory notes on driving the app in the cloud (`tools/measure_old_pc_app.py`).

**Scope.**
- Linux window: window close and an app exit request (`app.exit` with no code from a test hook only under the smoke flag).
- macOS Cmd+Q and the Quit menu item: write the exact hand check for the owner and run it on the owner Mac if one is available; state in the PR what stayed untried.

**Done means.** The e2e passes in the `build (Linux)` job; the hand check is written in `docs/agenti/drawing-unsaved.md`. `python3 tools/pre_pr.py` green.

**Out of scope.** New dialogs.

**Follow-ups.** Closing step of the brief.

## APP-KEYS-REAL-WINDOW

**Goal.** Check by hand, in real Windows and Linux app windows, that the app keys of PR 4590 work and do not clash with the system.

**Read first.** `docs/agenti/` app keys lines, `e2e_window.py`.

**Done means.** A table of key, system, result in the PR; any clash fixed or listed; the Linux window job covers the keys it can.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## APP-QUIT-JOBS-REAL

**Goal.** Try the quit question in the real Linux window (`e2e_window.py`) and by hand with Cmd+Q on macOS; reset the "job answered" flag when the Draw question is cancelled.

**Read first.** `e2e_window.py`, the quit question code of PR 4581.

**Done means.** The Linux window step is green, the macOS hand check is a table in the PR, the flag reset has a test.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## APP-WEBVIEW-REAL-WINDOW

**Goal.** In the real Linux window (`e2e_window.py`) assert the context menu is suppressed and F5 leaves the page state; check by hand on Windows and macOS (screenshots) that the report's Print works in each webview, else the button offers Save as PDF/HTML and says why.

**Read first.** `e2e_window.py`, `e2e_shim_manners.py`.

**Done means.** The step is green in the Linux window job and a hand-check table is in the PR.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## APP-NARROW-REAL-WINDOW

**Goal.** Check the 500 px minimum width and Windows Snap Layouts in the real Windows 11 and macOS windows: run the app, snap or tile the window to half of a 1366 x 768 screen, take screenshots of Data and Drawing, fix what overflows.

**Read first.** `e2e_app_narrow.py`, the window minimum of PR 4569.

**Done means.** Screenshots in the PR, the hand check written in the docs, `e2e_app_narrow.py` extended where a rule is missing.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## APP-START-FRAMES-REAL

**Goal.** Take frames at 50 ms steps from the real Linux window (`e2e_window.py` under xvfb) before and after the window-colour change of PR 4573, and check by hand on macOS and Windows. If a flash remains, build the window hidden and show it at the page's first paint with a 1.5 s fallback.

**Read first.** `e2e_window.py`, the start code of PR 4573.

**Done means.** Frames in the PR and the step in the Linux window job.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.

## APP-LINKS-MAC-WIN-CHECK: outside links in the real macOS and Windows windows

**Goal.** Proof that in the macOS and Windows app a `target="_blank"` link, a `window.open` and a plain outside link reach the system opener and the window stays on the app, as on Linux.

**Why.** APP-EXTERNAL-LINKS (`crates/mzlab-desktop/src/links.rs`, `docs/agenti/rust-desktop-window.md`) was tried only in the Linux window (`tests/e2e_window.py` `check_links`). No WebDriver reaches the WKWebView of macOS; `tests/e2e_smoke.py` runs the real window on every system through the app's own probe (`smoke.rs`).

**Scope.**
- Extend the smoke probe: with `MZLAB_OPEN_LOG` set, the page clicks the three kinds of link and the report says which URLs reached the log and whether the page is still the app. A scripted click may be a blocked pop-up in a webview: say per system what the probe can and cannot prove, and for what it cannot, write the two-line hand check (click "Report a problem" in the app: the browser opens).
- If a system drops the request before the handler, fix it in `links.rs` / `startup.rs` (for example a click interception in the shim that calls a command using the same `decide` rule) and keep one rule.

**Read first.** `links.rs`, `startup.rs` (`base_window`), `smoke.rs` and `tests/e2e_smoke.py` (how the probe drives the page without WebDriver), `e2e_window.py` `check_links`, `.github/workflows/desktop.yml`.

**Done means.** `e2e_smoke.py` asserts the links part on macOS and Windows runners where it can; the hand check is in `docs/agenti/rust-desktop-window.md`. `python3 tools/pre_pr.py` green.

**Out of scope.** Linux; new links; an opener plugin.

**Follow-ups.** Closing step of the brief.

## APP-WINDOW-STATE-MAC-WIN: the window remembers itself on macOS and Windows

**Goal.** Run the five hand checks of PR 4476 (Limits section) in the real macOS and Windows windows and fix what differs.

**Scope.** Extend `e2e_smoke.py` (runs on every system in `desktop.yml`) with a second start that reads the window size after a first run wrote `window.json`; on Windows also a kept maximised state.

**Read first.** `docs/agenti/rust-desktop-window-state.md`, `crates/mzlab-desktop/src/window_keep.rs` (`apply`, `settle`), `crates/mzlab-desktop/tests/e2e_smoke.py`.

**Done means.** The step is green on the macOS and Windows runners, or each difference is fixed with a test.

**Out of scope.** Several windows; reopening files.

**Follow-ups.** Closing step of the brief.

## APP-LINUX-FRAME-CHECK: the window without system frame works on GNOME and KDE

**Goal.** On Linux the app window can be resized from every edge, has a shadow, tiles with the desktop's keys (Super+Left / Right) and maximises, under GNOME and KDE, Wayland and X11. Where the frameless window cannot do one of these, Linux uses the desktop's own title bar.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). `crates/mzlab-desktop/src/startup.rs` uses `decorations(false)` on Linux as on Windows; Tauri documents `shadow` as unsupported on Linux, and client-side resize of an undecorated GTK window depends on the compositor. `tests/e2e_window.py` only checks minimise, maximise and close under openbox.

**Read first.** `startup.rs`, `shim/desktop-shim.js` (`#win-ctl`, dragging), `shim/desktop-titlebar.css`, `tests/e2e_window.py`, `docs/agenti/rust-desktop.md`, how the real window runs in CI (grep `e2e_window` in `docs/agenti/` and `.github/workflows/desktop.yml`).

**Scope.**
- Try in the cloud what can be tried: the AppImage under xvfb with a compositing window manager (mutter or kwin under X11; Wayland through `weston --backend=headless` if it runs); for each: resize by edge with a synthetic drag, tile keys, maximise by double click on the header, shadow (screenshot). Write the table; mark what could not be run.
- Fix what is ours (resize hit areas of a few pixels at the edges calling the window's start-resize, cursor shapes).
- If resize or tiling cannot work frameless on a mainstream desktop, switch Linux to `decorations(true)` and hide the page's window buttons there (class `desk-custom` off): the header stays a tool bar under the system bar. Say which way was taken and why; this follows the platform, so it needs no owner decision.

**Done means.** New `e2e_window.py` steps for what is automated (resize changes the inner size; maximise by double click); the table in the PR body and in `docs/agenti/rust-desktop.md` within its size cap. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** Windows (APP-WIN-CAPTION-NATIVE); Flatpak or Snap packages.

**Follow-ups.** Closing step of the brief.
