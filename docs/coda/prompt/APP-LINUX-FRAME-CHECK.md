Read docs/coda/BRIEF.md.

# APP-LINUX-FRAME-CHECK: the window without system frame works on GNOME and KDE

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
