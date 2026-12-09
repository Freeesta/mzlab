Read docs/coda/BRIEF.md.

# APP-WIN-CAPTION-NATIVE: the Windows title bar behaves like the system's

**Goal.** On Windows the page-drawn header keeps its look but answers like a system title bar: the Snap Layouts fly-out appears on the maximise button, a right click or Alt+Space on an empty part opens the system window menu, the bar dims when the window is inactive, the window keeps resize borders, shadow and rounded corners, and high-contrast themes are respected.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). `crates/mzlab-desktop/src/startup.rs` uses `decorations(false)` and `shim/desktop-shim.js` draws minimise / maximise / close in HTML. Microsoft: a custom bar must return `HTMAXBUTTON` from `WM_NCHITTEST` over its maximise button; empty parts drag, double click maximises, right click shows the system menu, elements go semi-transparent when inactive, caption buttons are 46 x 32 with Segoe Fluent glyphs (E921, E922, E923, E8BB).

**Read first.** `startup.rs`, `desktop-shim.js` (`#win-ctl`), `shim/desktop-titlebar.css`, `capabilities/default.json`, the Microsoft pages named in the study, the dev.to article on Snap Layouts in a frameless Tauri window (the webview child window receives the mouse, so the main window's hit test is never asked; the working technique is a small transparent native child window over the button that returns `HTMAXBUTTON` and forwards hover and click).

**Scope.**
- Snap fly-out: own small Win32 code behind `cfg(windows)` with the `windows` crate already in the tree if possible; a third-party plugin only if the own code is not feasible, with its weight from `cargo tree` in the PR. The overlay follows the button on resize, DPI change and maximise; hover and click reach the page.
- System menu on right click and Alt+Space; inactive look from focus events; glyphs and sizes as above; button colours in `forced-colors`.
- Check and state: resize from every edge and corner, shadow, rounded corners on Windows 11, Windows 10 look, 100 / 150 / 200 % scaling.
- The Windows job of `desktop.yml` runs `e2e_smoke.py` on a real window: add what can be asserted there (overlay window exists and sits on the button; inactive class). The fly-out itself needs a person: write the hand-check list.

**Done means.** Windows CI step green; hand-check list in the PR body, marked untried where no Windows machine was used. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** Going back to the system title bar on Windows (owner chose the header as title bar); Linux (APP-LINUX-FRAME-CHECK); minimum size (APP-MIN-SIZE-SNAP).

**Follow-ups.** Closing step of the brief.
